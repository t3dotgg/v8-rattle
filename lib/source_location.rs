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

use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::tnode::{IntPtrT, RawPtrT, UintPtrT};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::handles::traced_handles::{ClearWeaknessProcessor, ComputeWeaknessProcessor};
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::src::maglev::maglev_assembler::{EnsureWritableFastElementsClosure, MaglevAssembler, ZoneLabelRef};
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
    Float64ToTagged, Float64ToUint8Clamped, ForInNext, ForInPrepare, FulfillPromise, FunctionEntryStackCheck,
    FunctionEntryStackCheckGenerateCodeClosure, GapMove, GeneratorRestoreRegister, GeneratorStore, GenericAdd,
    GenericBitwiseAnd, GenericBitwiseNot, GenericBitwiseOr, GenericBitwiseXor, GenericDecrement, GenericDivide,
    GenericEqual, GenericExponentiate, GenericGreaterThan, GenericGreaterThanOrEqual, GenericIncrement,
    GenericLessThan, GenericLessThanOrEqual, GenericModulus, GenericMultiply, GenericNegate, GenericShiftLeft,
    GenericShiftRight, GenericShiftRightLogical, GenericStrictEqual, GenericSubtract,
    GetContinuationPreservedEmbedderData, GetIterator, GetKeyedGeneric, GetSecondReturnedValue, GetTemplateObject,
    HandleNoHeapWritesInterrupt, HasInPrototypeChain, HeapConstant, HoleyFloat64Constant,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Identity, InitialValue, InlinedAllocation,
    Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr,
    Int32BitwiseXor, Int32Compare, Int32Constant, Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow,
    Int32Divide, Int32DivideWithOverflow, Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow,
    Int32Multiply, Int32MultiplyOverflownBits, Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft,
    Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber,
    Int32ToString, Int32ToUint8Clamped, IntPtrConstant, IntPtrToBoolean, IntPtrToNumber, Jump, JumpLoop,
    LoadContextSlot, LoadContextSlotGenerateCodeClosure, LoadContextSlotNoCells, LoadDataViewByteLength,
    LoadDataViewDataPointer, LoadDictionaryField, LoadDoubleConstantTypedArrayElement, LoadDoubleDataViewElement,
    LoadDoubleTypedArrayElement, LoadEnumCacheLength, LoadFixedArrayElement, LoadFixedDoubleArrayElement, LoadFloat64,
    LoadGlobal, LoadHoleyFixedDoubleArrayElement, LoadInt32, LoadInt32DataViewElement, LoadNamedFromSuperGeneric,
    LoadNamedGeneric, LoadSignedIntConstantTypedArrayElement, LoadSignedIntTypedArrayElement, LoadTaggedField,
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
    ThrowReferenceErrorIfTdzHoleGenerateCodeClosure, ThrowSuperAlreadyCalledIfNotTdzHole,
    ThrowSuperAlreadyCalledIfNotTdzHoleGenerateCodeClosure, ThrowSuperNotCalledIfTdzHole,
    ThrowSuperNotCalledIfTdzHoleGenerateCodeClosure, ToBoolean, ToBooleanLogicalNot, ToName, ToNumberOrNumeric,
    ToNumberOrNumericGenerateCodeClosure, ToObject, ToString, TransitionAndStoreArrayElement, TransitionElementsKind,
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
use crate::src::maglev::x64::maglev_assembler_x64::{StringFromCharCodeClosure, TruncateDoubleToInt32Closure};
use crate::src::maglev::x64::maglev_ir_x64::{
    Int32DivideGenerateCodeClosure, Int32DivideWithOverflowGenerateCodeClosure,
    Int32ModulusWithOverflowGenerateCodeClosure, Int32ModulusWithOverflowGenerateCodeClosure_2,
    ReduceInterruptBudgetType,
};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{GlobalDictionary, NameDictionary, SimpleNameDictionary};
use crate::src::objects::hash_table::NameToIndexHashTable;
use crate::src::objects::objects::ObjectConversion;
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::transitions::TransitionArray;
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_object_gen::ObjectAssignAssemblerGenerateObjectAssignImplClosure;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1032_VALUE, SOURCE_LOCATION_IMPL_1093_VALUE, SOURCE_LOCATION_IMPL_1110_VALUE,
    SOURCE_LOCATION_IMPL_1111_VALUE, SOURCE_LOCATION_IMPL_1120_VALUE, SOURCE_LOCATION_IMPL_1122_VALUE,
    SOURCE_LOCATION_IMPL_1140_VALUE, SOURCE_LOCATION_IMPL_1154_VALUE, SOURCE_LOCATION_IMPL_1165_VALUE,
    SOURCE_LOCATION_IMPL_1247_VALUE, SOURCE_LOCATION_IMPL_1298_VALUE, SOURCE_LOCATION_IMPL_1304_VALUE,
    SOURCE_LOCATION_IMPL_1321_VALUE, SOURCE_LOCATION_IMPL_1323_VALUE, SOURCE_LOCATION_IMPL_1337_VALUE,
    SOURCE_LOCATION_IMPL_1338_VALUE, SOURCE_LOCATION_IMPL_1347_VALUE, SOURCE_LOCATION_IMPL_1360_VALUE,
    SOURCE_LOCATION_IMPL_1378_VALUE, SOURCE_LOCATION_IMPL_1383_VALUE, SOURCE_LOCATION_IMPL_1390_VALUE,
    SOURCE_LOCATION_IMPL_1397_VALUE, SOURCE_LOCATION_IMPL_1403_VALUE, SOURCE_LOCATION_IMPL_1438_VALUE,
    SOURCE_LOCATION_IMPL_1451_VALUE, SOURCE_LOCATION_IMPL_1480_VALUE, SOURCE_LOCATION_IMPL_1501_VALUE,
    SOURCE_LOCATION_IMPL_1504_VALUE, SOURCE_LOCATION_IMPL_1547_VALUE, SOURCE_LOCATION_IMPL_1574_VALUE,
    SOURCE_LOCATION_IMPL_1592_VALUE, SOURCE_LOCATION_IMPL_1593_VALUE, SOURCE_LOCATION_IMPL_1604_VALUE,
    SOURCE_LOCATION_IMPL_1698_VALUE, SOURCE_LOCATION_IMPL_1718_VALUE, SOURCE_LOCATION_IMPL_1732_VALUE,
    SOURCE_LOCATION_IMPL_1742_VALUE, SOURCE_LOCATION_IMPL_1767_VALUE, SOURCE_LOCATION_IMPL_1775_VALUE,
    SOURCE_LOCATION_IMPL_1776_VALUE, SOURCE_LOCATION_IMPL_1809_VALUE, SOURCE_LOCATION_IMPL_1810_VALUE,
    SOURCE_LOCATION_IMPL_1816_VALUE, SOURCE_LOCATION_IMPL_1838_VALUE, SOURCE_LOCATION_IMPL_1854_VALUE,
    SOURCE_LOCATION_IMPL_1869_VALUE, SOURCE_LOCATION_IMPL_1872_VALUE, SOURCE_LOCATION_IMPL_1878_VALUE,
    SOURCE_LOCATION_IMPL_1909_VALUE, SOURCE_LOCATION_IMPL_1910_VALUE, SOURCE_LOCATION_IMPL_1939_VALUE,
    SOURCE_LOCATION_IMPL_1996_VALUE, SOURCE_LOCATION_IMPL_2011_VALUE, SOURCE_LOCATION_IMPL_957_VALUE,
    SOURCE_LOCATION_IMPL_986_VALUE,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::js_trampoline_assembler::{
    GenerateFunctionLogNextExecutionImplClosure, GenerateMarkFlushedImplClosure,
    GenerateMarkLazyDeoptimizedImplClosure, GenerateMarkReoptimizeLazyDeoptimizedImplClosure,
    GenerateOptimizeMaglevEagerImplClosure, GenerateOptimizeTurbofanEagerImplClosure,
    GenerateStartMaglevOptimizeJobImplClosure, GenerateStartTurbofanOptimizeJobImplClosure,
};
#[cfg(feature = "builtins")]
use crate::src::ic::accessor_assembler::GenerateCloneObjectICClosure;
#[cfg(feature = "unittests")]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(feature = "unittests")]
use crate::include::cppgc::persistent::{BasicPersistent131072GCed, BasicPersistent8};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::SimpleGCedVtable;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{GCed, Parent};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformWithMockTime;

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

pub static SOURCE_LOCATION_IMPL_501_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../include/cppgc/default-platform.h".as_ptr(), _m_function_name: c"virtual std::unique_ptr<cppgc::JobHandle> cppgc::DefaultPlatform::PostJob(cppgc::TaskPriority, std::unique_ptr<cppgc::JobTask>)".as_ptr(), _m_line: 51, _m_column: 26 });

pub static SOURCE_LOCATION_IMPL_714_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../include/cppgc/internal/persistent-node.h".as_ptr(),
    _m_function_name: c"PersistentNode *cppgc::internal::PersistentRegion::AllocateNode(void *, TraceRootCallback)"
        .as_ptr(),
    _m_line: 157,
    _m_column: 35,
});

pub static SOURCE_LOCATION_IMPL_744_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/baseline/baseline-assembler-inl.h".as_ptr(),
    _m_function_name: c"void v8::internal::baseline::BaselineAssembler::RecordComment(const char *)".as_ptr(),
    _m_line: 56,
    _m_column: 6,
});

pub static SOURCE_LOCATION_IMPL_324_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/baseline/baseline-batch-compiler.cc".as_ptr(),
    _m_function_name: c"v8::internal::baseline::ConcurrentBaselineCompiler::ConcurrentBaselineCompiler(Isolate *)"
        .as_ptr(),
    _m_line: 196,
    _m_column: 47,
});

pub static SOURCE_LOCATION_IMPL_824_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/codegen/handler-table.cc".as_ptr(),
    _m_function_name: c"static int v8::internal::HandlerTable::EmitReturnTableStart(Assembler *)".as_ptr(),
    _m_line: 167,
    _m_column: 9,
});

pub static SOURCE_LOCATION_IMPL_771_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/codegen/maglev-safepoint-table.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MaglevSafepointTableBuilder::Emit(Assembler *, int)".as_ptr(),
    _m_line: 178,
    _m_column: 14,
});

pub static SOURCE_LOCATION_IMPL_524_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/codegen/safepoint-table.cc".as_ptr(),
    _m_function_name: c"void v8::internal::SafepointTableBuilder::Emit(Assembler *, int)".as_ptr(),
    _m_line: 489,
    _m_column: 14,
});

pub static SOURCE_LOCATION_IMPL_823_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/codegen/x64/macro-assembler-x64.cc".as_ptr(), _m_function_name: c"void v8::internal::CallApiFunctionAndReturn(MacroAssembler *, bool, Register, ExternalReference, Register, int, MemOperand *, MemOperand, bool)".as_ptr(), _m_line: 5407, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_107_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/codegen/x64/macro-assembler-x64.cc".as_ptr(), _m_function_name: c"void v8::internal::CallApiFunctionAndReturn(MacroAssembler *, bool, Register, ExternalReference, Register, int, MemOperand *, MemOperand, bool)".as_ptr(), _m_line: 5419, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_803_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/codegen/x64/macro-assembler-x64.cc".as_ptr(), _m_function_name: c"void v8::internal::CallApiFunctionAndReturn(MacroAssembler *, bool, Register, ExternalReference, Register, int, MemOperand *, MemOperand, bool)".as_ptr(), _m_line: 5435, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_446_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/codegen/x64/macro-assembler-x64.cc".as_ptr(), _m_function_name: c"void v8::internal::CallApiFunctionAndReturn(MacroAssembler *, bool, Register, ExternalReference, Register, int, MemOperand *, MemOperand, bool)".as_ptr(), _m_line: 5451, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_391_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/codegen/x64/macro-assembler-x64.cc".as_ptr(), _m_function_name: c"void v8::internal::CallApiFunctionAndReturn(MacroAssembler *, bool, Register, ExternalReference, Register, int, MemOperand *, MemOperand, bool)".as_ptr(), _m_line: 5523, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_350_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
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

pub static SOURCE_LOCATION_IMPL_316_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/compiler-dispatcher/optimizing-compile-dispatcher.cc".as_ptr(),
    _m_function_name: c"void v8::internal::OptimizingCompileTaskExecutor::EnsureStarted()".as_ptr(),
    _m_line: 115,
    _m_column: 45,
});

pub static SOURCE_LOCATION_IMPL_516_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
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

pub static SOURCE_LOCATION_IMPL_325_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/compiler/backend/code-generator.cc".as_ptr(),
    _m_function_name: c"void v8::internal::compiler::CodeGenerator::AssembleCode()".as_ptr(),
    _m_line: 273,
    _m_column: 13,
});

pub static SOURCE_LOCATION_IMPL_449_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/compiler/backend/code-generator.cc".as_ptr(),
    _m_function_name: c"void v8::internal::compiler::CodeGenerator::AssembleCode()".as_ptr(),
    _m_line: 368,
    _m_column: 13,
});

pub static SOURCE_LOCATION_IMPL_855_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/compiler/backend/x64/code-generator-x64.cc".as_ptr(),
    _m_function_name:
        c"void v8::internal::compiler::CodeGenerator::AssembleArchDeoptBranch(Instruction *, BranchInfo *)".as_ptr(),
    _m_line: 8142,
    _m_column: 8,
});

pub static SOURCE_LOCATION_IMPL_79_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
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

pub static SOURCE_LOCATION_IMPL_739_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/compiler/turboshaft/machine-lowering-reducer-inl.h".as_ptr(), _m_function_name: c"Uninitialized<SeqTwoByteString> v8::internal::compiler::turboshaft::MachineLoweringReducer<v8::internal::compiler::turboshaft::FastApiCallLoweringReducer<v8::internal::compiler::turboshaft::VariableReducer<v8::internal::compiler::turboshaft::SelectLoweringReducer<v8::internal::compiler::turboshaft::MachineOptimizationReducer<v8::internal::compiler::turboshaft::EmitProjectionReducer<v8::internal::compiler::turboshaft::ValueNumberingReducer<v8::internal::compiler::turboshaft::AssemblerOpInterface<v8::internal::compiler::turboshaft::ReducerBase<v8::internal::compiler::turboshaft::GraphEmitter<v8::internal::compiler::turboshaft::StackBottom<v8::internal::compiler::turboshaft::Assembler<v8::internal::compiler::turboshaft::GraphVisitor, v8::internal::compiler::turboshaft::WasmLoweringReducer, v8::internal::compiler::turboshaft::StringEscapeAnalysisReducer, v8::internal::compiler::turboshaft::JSGenericLoweringReducer, v8::internal::compiler::turboshaft::DataViewLoweringReducer, v8::internal::compiler::turboshaft::MachineLoweringReducer, v8::internal::compiler::turboshaft::FastApiCallLoweringReducer, v8::internal::compiler::turboshaft::VariableReducer, v8::internal::compiler::turboshaft::SelectLoweringReducer, v8::internal::compiler::turboshaft::MachineOptimizationReducer, v8::internal::compiler::turboshaft::ValueNumberingReducer>, v8::base::tmp::list1<v8::internal::compiler::turboshaft::GraphVisitor, v8::internal::compiler::turboshaft::WasmLoweringReducer, v8::internal::compiler::turboshaft::StringEscapeAnalysisReducer, v8::internal::compiler::turboshaft::JSGenericLoweringReducer, v8::internal::compiler::turboshaft::DataViewLoweringReducer, v8::internal::compiler::turboshaft::MachineLoweringReducer, v8::internal::compiler::turboshaft::FastApiCallLoweringReducer, v8::internal::compiler::turboshaft::VariableReducer, v8::internal::compiler::turboshaft::SelectLoweringReducer, v8::internal::compiler::turboshaft::MachineOptimizationReducer, v8::internal::compiler::turboshaft::EmitProjectionReducer, v8::internal::compiler::turboshaft::ValueNumberingReducer, v8::internal::compiler::turboshaft::AssemblerOpInterface, v8::internal::compiler::turboshaft::ReducerBase, v8::internal::compiler::turboshaft::GraphEmitter>>>>>>>>>>>>::AllocateSeqTwoByteString(uint32_t, AllocationType) [Next = v8::internal::compiler::turboshaft::FastApiCallLoweringReducer<v8::internal::compiler::turboshaft::VariableReducer<v8::internal::compiler::turboshaft::SelectLoweringReducer<v8::internal::compiler::turboshaft::MachineOptimizationReducer<v8::internal::compiler::turboshaft::EmitProjectionReducer<v8::internal::compiler::turboshaft::ValueNumberingReducer<v8::internal::compiler::turboshaft::AssemblerOpInterface<v8::internal::compiler::turboshaft::ReducerBase<v8::internal::compiler::turboshaft::GraphEmitter<v8::internal::compiler::turboshaft::StackBottom<v8::internal::compiler::turboshaft::Assembler<v8::internal::compiler::turboshaft::GraphVisitor, v8::internal::compiler::turboshaft::WasmLoweringReducer, v8::internal::compiler::turboshaft::StringEscapeAnalysisReducer, v8::internal::compiler::turboshaft::JSGenericLoweringReducer, v8::internal::compiler::turboshaft::DataViewLoweringReducer, v8::internal::compiler::turboshaft::MachineLoweringReducer, v8::internal::compiler::turboshaft::FastApiCallLoweringReducer, v8::internal::compiler::turboshaft::VariableReducer, v8::internal::compiler::turboshaft::SelectLoweringReducer, v8::internal::compiler::turboshaft::MachineOptimizationReducer, v8::internal::compiler::turboshaft::ValueNumberingReducer>, v8::base::tmp::list1<v8::internal::compiler::turboshaft::GraphVisitor, v8::internal::compiler::turboshaft::WasmLoweringReducer, v8::internal::compiler::turboshaft::StringEscapeAnalysisReducer, v8::internal::compiler::turboshaft::JSGenericLoweringReducer, v8::internal::compiler::turboshaft::DataViewLoweringReducer, v8::internal::compiler::turboshaft::MachineLoweringReducer, v8::internal::compiler::turboshaft::FastApiCallLoweringReducer, v8::internal::compiler::turboshaft::VariableReducer, v8::internal::compiler::turboshaft::SelectLoweringReducer, v8::internal::compiler::turboshaft::MachineOptimizationReducer, v8::internal::compiler::turboshaft::EmitProjectionReducer, v8::internal::compiler::turboshaft::ValueNumberingReducer, v8::internal::compiler::turboshaft::AssemblerOpInterface, v8::internal::compiler::turboshaft::ReducerBase, v8::internal::compiler::turboshaft::GraphEmitter>>>>>>>>>>>]".as_ptr(), _m_line: 4523, _m_column: 20 });

pub static SOURCE_LOCATION_IMPL_748_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/execution/futex-emulation.cc".as_ptr(), _m_function_name: c"static Tagged<Object> v8::internal::FutexEmulation::WaitAsync(Isolate *, DirectHandle<JSArrayBuffer>, size_t, T, bool, int64_t, CallType) [T = int]".as_ptr(), _m_line: 641, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_388_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/execution/futex-emulation.cc".as_ptr(), _m_function_name: c"static Tagged<Object> v8::internal::FutexEmulation::WaitAsync(Isolate *, DirectHandle<JSArrayBuffer>, size_t, T, bool, int64_t, CallType) [T = long]".as_ptr(), _m_line: 641, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_317_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/execution/futex-emulation.cc".as_ptr(),
    _m_function_name: c"static void v8::internal::FutexEmulation::NotifyAsyncWaiter(FutexWaitListNode *)".as_ptr(),
    _m_line: 210,
    _m_column: 38,
});

pub static SOURCE_LOCATION_IMPL_364_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/execution/isolate.cc".as_ptr(),
    _m_function_name: c"v8::internal::Isolate::Isolate(IsolateGroup *)".as_ptr(),
    _m_line: 4855,
    _m_column: 10,
});

pub static SOURCE_LOCATION_IMPL_346_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/execution/isolate.cc".as_ptr(),
    _m_function_name: c"void v8::internal::Isolate::RegisterMicrotaskQueue(MicrotaskQueue *)".as_ptr(),
    _m_line: 5118,
    _m_column: 31,
});

pub static SOURCE_LOCATION_IMPL_638_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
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

pub static SOURCE_LOCATION_IMPL_534_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/handles/traced-handles.cc".as_ptr(), _m_function_name: c"void v8::internal::(anonymous namespace)::ParallelWeakHandlesProcessor<v8::internal::(anonymous namespace)::ClearWeaknessProcessor>::Run() [Derived = v8::internal::(anonymous namespace)::ClearWeaknessProcessor]".as_ptr(), _m_line: 498, _m_column: 11 });

pub static SOURCE_LOCATION_IMPL_522_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/handles/traced-handles.cc".as_ptr(), _m_function_name: c"void v8::internal::(anonymous namespace)::ParallelWeakHandlesProcessor<v8::internal::(anonymous namespace)::ComputeWeaknessProcessor>::Run() [Derived = v8::internal::(anonymous namespace)::ComputeWeaknessProcessor]".as_ptr(), _m_line: 498, _m_column: 11 });

pub static SOURCE_LOCATION_IMPL_283_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/array-buffer-sweeper.cc".as_ptr(), _m_function_name: c"v8::internal::ArrayBufferSweeper::SweepingState::SweepingState(Heap *, ArrayBufferList, ArrayBufferList, ArrayBufferSweeper::SweepingType, ArrayBufferSweeper::TreatAllYoungAsPromoted, uint64_t)".as_ptr(), _m_line: 248, _m_column: 45 });

pub static SOURCE_LOCATION_IMPL_390_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/collection-barrier.cc".as_ptr(),
    _m_function_name: c"bool v8::internal::CollectionBarrier::TryRequestGC(RequestedGCKind)".as_ptr(),
    _m_line: 118,
    _m_column: 30,
});

pub static SOURCE_LOCATION_IMPL_97_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/concurrent-marking.cc".as_ptr(),
    _m_function_name: c"void v8::internal::ConcurrentMarking::TryScheduleJob(GarbageCollector, TaskPriority)".as_ptr(),
    _m_line: 683,
    _m_column: 45,
});

pub static SOURCE_LOCATION_IMPL_454_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/concurrent-marking.cc".as_ptr(),
    _m_function_name: c"void v8::internal::ConcurrentMarking::TryScheduleJob(GarbageCollector, TaskPriority)".as_ptr(),
    _m_line: 694,
    _m_column: 45,
});

pub static SOURCE_LOCATION_IMPL_337_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/cppgc-internal/caged-heap.cc".as_ptr(),
    _m_function_name: c"static CagedHeap::Reservation cppgc::internal::CagedHeap::ReserveCagedHeap(PageAllocator &)"
        .as_ptr(),
    _m_line: 150,
    _m_column: 24,
});

pub static SOURCE_LOCATION_IMPL_282_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/cppgc-internal/caged-heap.cc".as_ptr(),
    _m_function_name: c"static void cppgc::internal::CagedHeap::CommitAgeTable(PageAllocator &)".as_ptr(),
    _m_line: 226,
    _m_column: 26,
});

pub static SOURCE_LOCATION_IMPL_692_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-internal/gc-invoker.cc".as_ptr(), _m_function_name: c"static Handle cppgc::internal::GCInvoker::GCInvokerImpl::GCTask::Post(GarbageCollector *, cppgc::TaskRunner *, GCConfig)".as_ptr(), _m_line: 52, _m_column: 15 });

pub static SOURCE_LOCATION_IMPL_655_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-internal/marker.cc".as_ptr(), _m_function_name: c"static MarkerBase::IncrementalMarkingTask::Handle cppgc::internal::MarkerBase::IncrementalMarkingTask::Post(cppgc::TaskRunner *, MarkerBase *)".as_ptr(), _m_line: 132, _m_column: 13 });

pub static SOURCE_LOCATION_IMPL_521_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-internal/marker.cc".as_ptr(), _m_function_name: c"static MarkerBase::IncrementalMarkingTask::Handle cppgc::internal::MarkerBase::IncrementalMarkingTask::Post(cppgc::TaskRunner *, MarkerBase *)".as_ptr(), _m_line: 134, _m_column: 13 });

pub static SOURCE_LOCATION_IMPL_220_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-internal/object-allocator.cc".as_ptr(), _m_function_name: c"void *cppgc::internal::ObjectAllocator::OutOfLineAllocateImpl(NormalPageSpace &, size_t, AlignVal, GCInfoIndex, MayContainMixins)".as_ptr(), _m_line: 196, _m_column: 19 });

pub static SOURCE_LOCATION_IMPL_30_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-internal/object-allocator.cc".as_ptr(), _m_function_name: c"void *cppgc::internal::ObjectAllocator::OutOfLineAllocateImpl(NormalPageSpace &, size_t, AlignVal, GCInfoIndex, MayContainMixins)".as_ptr(), _m_line: 230, _m_column: 17 });

pub static SOURCE_LOCATION_IMPL_129_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/cppgc-internal/persistent-node.cc".as_ptr(),
    _m_function_name: c"void cppgc::internal::PersistentRegionBase::RefillFreeList()".as_ptr(),
    _m_line: 70,
    _m_column: 17,
});

pub static SOURCE_LOCATION_IMPL_835_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-internal/sweeper.cc".as_ptr(), _m_function_name: c"static Handle cppgc::internal::Sweeper::SweeperImpl::IncrementalSweepTask::Post(SweeperImpl &, const std::shared_ptr<cppgc::TaskRunner> &, cppgc::TaskPriority, std::optional<v8::base::TimeDelta>)".as_ptr(), _m_line: 1463, _m_column: 17 });

pub static SOURCE_LOCATION_IMPL_68_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-internal/sweeper.cc".as_ptr(), _m_function_name: c"static Handle cppgc::internal::Sweeper::SweeperImpl::IncrementalSweepTask::Post(SweeperImpl &, const std::shared_ptr<cppgc::TaskRunner> &, cppgc::TaskPriority, std::optional<v8::base::TimeDelta>)".as_ptr(), _m_line: 1466, _m_column: 17 });

pub static SOURCE_LOCATION_IMPL_188_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-js/cpp-heap.cc".as_ptr(), _m_function_name: c"virtual std::unique_ptr<JobHandle> v8::internal::(anonymous namespace)::CppgcPlatformAdapter::PostJob(TaskPriority, std::unique_ptr<JobTask>)".as_ptr(), _m_line: 194, _m_column: 23 });

pub static SOURCE_LOCATION_IMPL_644_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/cppgc-js/cpp-heap.cc".as_ptr(),
    _m_function_name:
        c"virtual void v8::internal::(anonymous namespace)::CollectCustomSpaceStatisticsAtLastGCTask::Run()".as_ptr(),
    _m_line: 1307,
    _m_column: 52,
});

pub static SOURCE_LOCATION_IMPL_138_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/cppgc-js/cpp-heap.cc".as_ptr(), _m_function_name: c"void v8::internal::CppHeap::CollectCustomSpaceStatisticsAtLastGC(std::vector<cppgc::CustomSpaceIndex>, std::unique_ptr<CustomSpaceStatisticsReceiver>)".as_ptr(), _m_line: 1334, _m_column: 44 });

pub static SOURCE_LOCATION_IMPL_297_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/heap.cc".as_ptr(),
    _m_function_name: c"static void v8::internal::StressConcurrentAllocationTask::Schedule(Isolate *)".as_ptr(),
    _m_line: 5879,
    _m_column: 31,
});

pub static SOURCE_LOCATION_IMPL_254_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/heap.cc".as_ptr(),
    _m_function_name: c"static void v8::internal::TaskOnContextDispose::TryPostJob(Heap *, size_t, GCEpoch)".as_ptr(),
    _m_line: 1691,
    _m_column: 20,
});

pub static SOURCE_LOCATION_IMPL_448_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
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

pub static SOURCE_LOCATION_IMPL_231_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/heap.cc".as_ptr(),
    _m_function_name: c"void v8::internal::Heap::MemoryPressureNotification(MemoryPressureLevel, bool)".as_ptr(),
    _m_line: 4010,
    _m_column: 21,
});

pub static SOURCE_LOCATION_IMPL_174_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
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

pub static SOURCE_LOCATION_IMPL_790_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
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

pub static SOURCE_LOCATION_IMPL_628_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/mark-compact.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MarkCompactCollector::UpdatePointersAfterEvacuation()".as_ptr(),
    _m_line: 5574,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_541_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/memory-balancer.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MemoryBalancer::PostHeartbeatTask()".as_ptr(),
    _m_line: 105,
    _m_column: 37,
});

pub static SOURCE_LOCATION_IMPL_238_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/memory-measurement.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MemoryMeasurement::ScheduleGCTask(v8::MeasureMemoryExecution)".as_ptr(),
    _m_line: 330,
    _m_column: 19,
});

pub static SOURCE_LOCATION_IMPL_103_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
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

pub static SOURCE_LOCATION_IMPL_340_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/memory-pool.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MemoryPool::PostDelayedReleaseTask(Isolate *, base::TimeDelta)".as_ptr(),
    _m_line: 504,
    _m_column: 29,
});

pub static SOURCE_LOCATION_IMPL_512_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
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

pub static SOURCE_LOCATION_IMPL_474_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/memory-reducer.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MemoryReducer::ScheduleTimer(double)".as_ptr(),
    _m_line: 248,
    _m_column: 17,
});

pub static SOURCE_LOCATION_IMPL_635_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/minor-gc-job.cc".as_ptr(),
    _m_function_name: c"void v8::internal::MinorGCJob::TryScheduleTask()".as_ptr(),
    _m_line: 149,
    _m_column: 17,
});

pub static SOURCE_LOCATION_IMPL_375_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/safepoint.cc".as_ptr(),
    _m_function_name:
        c"void v8::internal::IsolateSafepoint::InitiateGlobalSafepointScope(Isolate *, PerClientSafepointData *)"
            .as_ptr(),
    _m_line: 107,
    _m_column: 51,
});

pub static SOURCE_LOCATION_IMPL_246_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/scavenger.cc".as_ptr(),
    _m_function_name: c"void v8::internal::ScavengerCollector::CollectGarbage()".as_ptr(),
    _m_line: 1769,
    _m_column: 71,
});

pub static SOURCE_LOCATION_IMPL_491_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/heap/scavenger.cc".as_ptr(),
    _m_function_name:
        c"void v8::internal::ScavengerCollector::QuarantinedPageSweeper::StartSweeping(const PinnedObjects &&)".as_ptr(),
    _m_line: 1453,
    _m_column: 43,
});

pub static SOURCE_LOCATION_IMPL_717_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/sweeper.cc".as_ptr(), _m_function_name: c"void v8::internal::Sweeper::SweepingState<v8::internal::Sweeper::SweepingScope::kMajor>::Resume() [scope = v8::internal::Sweeper::SweepingScope::kMajor]".as_ptr(), _m_line: 389, _m_column: 43 });

pub static SOURCE_LOCATION_IMPL_53_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/sweeper.cc".as_ptr(), _m_function_name: c"void v8::internal::Sweeper::SweepingState<v8::internal::Sweeper::SweepingScope::kMajor>::StartConcurrentSweeping() [scope = v8::internal::Sweeper::SweepingScope::kMajor]".as_ptr(), _m_line: 356, _m_column: 45 });

pub static SOURCE_LOCATION_IMPL_749_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/heap/sweeper.cc".as_ptr(), _m_function_name: c"void v8::internal::Sweeper::SweepingState<v8::internal::Sweeper::SweepingScope::kMinor>::StartConcurrentSweeping() [scope = v8::internal::Sweeper::SweepingScope::kMinor]".as_ptr(), _m_line: 356, _m_column: 45 });

pub static SOURCE_LOCATION_IMPL_409_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/inspector/inspected-context.cc".as_ptr(), _m_function_name: c"static void v8_inspector::InspectedContext::WeakCallbackData::resetContext(const v8::WeakCallbackInfo<WeakCallbackData> &)".as_ptr(), _m_line: 45, _m_column: 11 });

pub static SOURCE_LOCATION_IMPL_407_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/inspector/v8-console.cc".as_ptr(), _m_function_name: c"v8_inspector::V8Console::CommandLineAPIScope::CommandLineAPIScope(v8::Local<v8::Context>, v8::Local<v8::Object>, v8::Local<v8::Object>)".as_ptr(), _m_line: 1125, _m_column: 7 });

pub static SOURCE_LOCATION_IMPL_153_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/inspector/v8-debugger.cc".as_ptr(),
    _m_function_name: c"v8_inspector::V8Debugger::V8Debugger(v8::Isolate *, V8InspectorImpl *)".as_ptr(),
    _m_line: 79,
    _m_column: 13,
});

pub static SOURCE_LOCATION_IMPL_792_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/inspector/v8-heap-profiler-agent-impl.cc".as_ptr(),
    _m_function_name:
        c"virtual void v8_inspector::V8HeapProfilerAgentImpl::collectGarbage(std::unique_ptr<CollectGarbageCallback>)"
            .as_ptr(),
    _m_line: 302,
    _m_column: 9,
});

pub static SOURCE_LOCATION_IMPL_17_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/inspector/v8-heap-profiler-agent-impl.cc".as_ptr(), _m_function_name: c"virtual void v8_inspector::V8HeapProfilerAgentImpl::takeHeapSnapshot(std::optional<bool>, std::optional<bool>, std::optional<bool>, std::optional<bool>, std::unique_ptr<TakeHeapSnapshotCallback>)".as_ptr(), _m_line: 381, _m_column: 16 });

pub static SOURCE_LOCATION_IMPL_780_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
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

pub static SOURCE_LOCATION_IMPL_109_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/inspector/v8-inspector-session-impl.cc".as_ptr(), _m_function_name: c"v8_inspector::V8InspectorSessionImpl::V8InspectorSessionImpl(V8InspectorImpl *, int, int, V8Inspector::ManagedChannel *, StringView, V8Inspector::ClientTrustLevel, std::shared_ptr<V8DebuggerBarrier>, V8EmbedderState)".as_ptr(), _m_line: 114, _m_column: 7 });

pub static SOURCE_LOCATION_IMPL_230_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/libplatform/default-job.cc".as_ptr(),
    _m_function_name: c"void v8::platform::DefaultJobState::CallOnWorkerThread(TaskPriority, std::unique_ptr<Task>)"
        .as_ptr(),
    _m_line: 217,
    _m_column: 14,
});

pub static SOURCE_LOCATION_IMPL_112_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/libplatform/default-platform.cc".as_ptr(), _m_function_name: c"virtual void v8::platform::DefaultPlatform::PostDelayedTaskOnWorkerThreadImpl(TaskPriority, std::unique_ptr<Task>, double, const SourceLocation &)".as_ptr(), _m_line: 241, _m_column: 40 });

pub static SOURCE_LOCATION_IMPL_791_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/libplatform/default-platform.cc".as_ptr(), _m_function_name: c"virtual void v8::platform::DefaultPlatform::PostTaskOnWorkerThreadImpl(TaskPriority, std::unique_ptr<Task>, const SourceLocation &)".as_ptr(), _m_line: 228, _m_column: 40 });

pub static SOURCE_LOCATION_IMPL_399_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/logging/metrics.cc".as_ptr(),
    _m_function_name: c"void v8::internal::metrics::Recorder::Delay(std::unique_ptr<Recorder::DelayedEventBase> &&)"
        .as_ptr(),
    _m_line: 56,
    _m_column: 30,
});

pub static SOURCE_LOCATION_IMPL_640_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-assembler.cc:150:7), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::RegisterSnapshot &>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_36_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:1446:9), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::maglev::FunctionEntryStackCheck *, v8::internal::Builtin &, const int &>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_530_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:3398:7), Args = <v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::LoadContextSlot *, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_29_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:4542:7), Args = <v8::internal::Register &, v8::internal::Register &, v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::StoreContextSlotWithWriteBarrier *, v8::internal::maglev::ZoneLabelRef &, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_649_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:5152:9), Args = <const v8::internal::maglev::RegisterSnapshot &, v8::internal::Register &, v8::internal::Register &, v8::internal::Register &, v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::HasInPrototypeChain *, v8::internal::maglev::ZoneLabelRef &, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_222_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:6795:7), Args = <v8::internal::Object::Conversion, v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::ToNumberOrNumeric *, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_779_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:6930:7), Args = <v8::internal::maglev::ThrowReferenceErrorIfTdzHole *>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_517_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:6960:7), Args = <v8::internal::maglev::ThrowSuperNotCalledIfTdzHole *>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_695_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/maglev-ir.cc:6990:7), Args = <v8::internal::maglev::ThrowSuperAlreadyCalledIfNotTdzHole *>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_38_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/x64/maglev-assembler-x64.cc:124:7), Args = <v8::internal::maglev::RegisterSnapshot &, v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &, v8::internal::Register &, v8::internal::Register &>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_531_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/x64/maglev-assembler-x64.cc:420:7), Args = <v8::internal::XMMRegister &, v8::internal::Register &, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_416_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/x64/maglev-ir-x64.cc:315:7), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_858_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/x64/maglev-ir-x64.cc:495:7), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &, v8::internal::maglev::Int32ModulusWithOverflow *>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_423_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/x64/maglev-ir-x64.cc:507:7), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &, v8::internal::Register &, v8::internal::maglev::Int32ModulusWithOverflow *>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_72_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = (lambda at ../../src/maglev/x64/maglev-ir-x64.cc:575:7), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::Register &, v8::internal::maglev::Int32DivideWithOverflow *>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_146_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = void (&)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::RegisterSnapshot, v8::internal::Register, v8::internal::Builtin, int, v8::internal::maglev::ZoneLabelRef), Args = <v8::internal::maglev::RegisterSnapshot &, v8::internal::Register &, v8::internal::Builtin, int &, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_335_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = void (&)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::RegisterSnapshot, v8::internal::Register, v8::internal::Builtin, v8::internal::Register, v8::internal::maglev::ZoneLabelRef), Args = <v8::internal::maglev::RegisterSnapshot &, v8::internal::Register &, v8::internal::Builtin, v8::internal::Register &, v8::internal::maglev::ZoneLabelRef &>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_515_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler-inl.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::JumpToDeferredIf(Condition, Function &&, Args &&...) [Function = void (&)(v8::internal::maglev::MaglevAssembler *, v8::internal::maglev::ZoneLabelRef, v8::internal::maglev::Node *, v8::internal::maglev::(anonymous namespace)::ReduceInterruptBudgetType), Args = <v8::internal::maglev::ZoneLabelRef &, v8::internal::maglev::Node *&, v8::internal::maglev::(anonymous namespace)::ReduceInterruptBudgetType &>]".as_ptr(), _m_line: 261, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_67_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/maglev/maglev-assembler.cc".as_ptr(),
    _m_function_name:
        c"void v8::internal::maglev::MaglevAssembler::ToBoolean(Register, CheckType, ZoneLabelRef, ZoneLabelRef, bool)"
            .as_ptr(),
    _m_line: 175,
    _m_column: 7,
});

pub static SOURCE_LOCATION_IMPL_526_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckValueEqualsString]".as_ptr(), _m_line: 1149, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_470_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::Deopt]".as_ptr(), _m_line: 1149, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_32_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::Int32DivideWithOverflow]".as_ptr(), _m_line: 1149, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_329_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::Int32ModulusWithOverflow]".as_ptr(), _m_line: 1149, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_177_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::ReduceInterruptBudgetForLoop]".as_ptr(), _m_line: 1149, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_510_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeopt(NodeT *, DeoptimizeReason) [NodeT = v8::internal::maglev::TransitionElementsKindOrCheckMap]".as_ptr(), _m_line: 1149, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_74_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckJSDataViewBounds]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_479_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckNotHole]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_48_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckNotUndefined]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_374_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckNumber]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_574_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckTypedArrayValid]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_253_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckUint32IsSmi]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_292_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckValueEqualsString]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_596_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::CheckedIntPtrToInt32]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_338_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32AbsWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_808_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32AddWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_605_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32DecrementWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_39_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32DivideWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_767_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32IncrementWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_235_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32ModulusWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_607_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32MultiplyWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_444_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32NegateWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_672_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIf(Condition, DeoptimizeReason, NodeT *) [NodeT = v8::internal::maglev::Int32SubtractWithOverflow]".as_ptr(), _m_line: 1157, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_262_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfNotSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckSmi]".as_ptr(), _m_line: 1171, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_699_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfNotSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckedSmiUntag]".as_ptr(), _m_line: 1171, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_381_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckHeapObject]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_300_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckInstanceType]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_871_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckJSReceiverOrNullOrUndefined]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_673_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckMapsWithMigrationAndDeopt]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_536_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckMapsWithMigration]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_704_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckMaps]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_321_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckStringOrOddball]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_154_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckStringOrStringWrapper]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_21_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckString]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_716_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckSymbol]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_839_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckValueEqualsString]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_862_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::CheckedInternalizedString]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_451_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-assembler.h".as_ptr(), _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptIfSmi(NodeT *, Register, DeoptimizeReason) [NodeT = v8::internal::maglev::MaybeGrowFastElements]".as_ptr(), _m_line: 1164, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_614_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"BlockProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::PreProcessBasicBlock(BasicBlock *)".as_ptr(), _m_line: 829, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_296_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Abort]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_278_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AllocateElementsArray]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_91_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AllocateElementsArray]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_173_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AllocationBlock]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_472_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AllocationBlock]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_668_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ArgumentsElements]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_28_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ArgumentsElements]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_870_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ArgumentsLength]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_587_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ArgumentsLength]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_667_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssertEscapeAnalysisElided]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_760_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssertInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_394_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssertPeeled]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_248_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssertRangeFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_264_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssertRangeInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_724_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssumeMap]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_467_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::AssumeType]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_259_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntBinaryOperation]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_209_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntBinaryOperation]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_197_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntCompare]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_289_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntCompare]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_323_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntNegate]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_604_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BigIntNegate]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_77_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfFloat64Compare]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_164_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfFloat64IsHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_452_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfFloat64IsUndefinedOrHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_436_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfFloat64ToBooleanTrue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_37_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfHoleyFloat64ToBooleanTrue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_630_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfInt32BitwiseAndNonZero]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_826_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfInt32Compare]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_532_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfInt32ToBooleanTrue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_464_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfIntPtrToBooleanTrue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_257_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfJSReceiver]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_100_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfReferenceEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_713_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfRootConstant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_241_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfSmi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_626_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfToBooleanTrue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_73_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfTypedArrayBounds]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_549_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfUint32Compare]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_133_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfUndefinedOrNull]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_132_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BranchIfUndetectable]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_570_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BuiltinStringFromCharCode]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_495_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BuiltinStringFromCharCode]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_518_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BuiltinStringPrototypeCharCodeOrCodePointAt]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_420_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::BuiltinStringPrototypeCharCodeOrCodePointAt]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_728_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallBuiltin]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_542_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallBuiltin]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_307_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallForwardVarargs]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_108_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallForwardVarargs]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_788_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownApiFunction]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_137_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownApiFunction]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_613_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownBuiltin]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_93_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownBuiltin]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_62_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownJSFunction]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_723_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallKnownJSFunction]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_678_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallRuntime]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_483_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallRuntime]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_319_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallSelf]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_576_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallSelf]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_772_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallWithArrayLike]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_117_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallWithArrayLike]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_529_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallWithSpread]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_720_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CallWithSpread]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_718_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Call]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_651_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Call]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_402_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeFloat64ToHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_504_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeFloat64ToHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_434_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeInt32ToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_334_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeInt32ToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_783_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeInt32ToHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_822_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeInt32ToHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_26_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeIntPtrToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_693_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeIntPtrToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_848_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeUint32ToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_85_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeUint32ToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_606_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeUint32ToHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_556_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ChangeUint32ToHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_834_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckCacheIndicesNotCleared]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_786_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckConstructResult]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_270_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckConstructResult]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_203_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckDerivedConstructResult]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_609_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckDerivedConstructResult]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_172_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckDetectableCallable]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_814_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckDynamicValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_4_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckFloat64IsSmi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_641_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckFloat64SameValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_84_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckHeapObject]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_610_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckHoleyFloat64IsSmi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_499_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckHoleyFloat64NotHoleOrUndefined]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_361_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckHomomorphicMap]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_863_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckInstanceType]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_179_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckInt32Condition]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_184_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckInt32IsSmi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_60_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckIntPtrIsSmi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_804_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckJSDataViewBounds]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_582_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckJSReceiverOrNullOrUndefined]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_27_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckMaglevType]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_99_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckMapsWithAlreadyLoadedMap]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_622_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckMapsWithMigrationAndDeopt]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_460_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckMapsWithMigration]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_126_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckMaps]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_503_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckNotHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_98_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckNotUndefined]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_311_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckNumber]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_547_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckSmi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_795_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckStringOrOddball]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_603_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckStringOrStringWrapper]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_318_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_840_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckSymbol]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_69_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckTypedArrayBounds]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_820_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckTypedArrayValid]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_148_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckUint32IsSmi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_562_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckValueEqualsInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_201_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckValueEqualsString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_441_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_149_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_757_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_476_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToSmiSizedInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_506_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToSmiSizedInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_457_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToUint32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_666_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedFloat64ToUint32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_191_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_94_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_272_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_726_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_170_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToSmiSizedInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_226_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToSmiSizedInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_777_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToUint32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_377_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedHoleyFloat64ToUint32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_275_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedInt32ToUint32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_157_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedInt32ToUint32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_569_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedIntPtrToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_478_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedIntPtrToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_608_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedIntPtrToUint32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_306_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedIntPtrToUint32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_794_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedInternalizedString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_754_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedInternalizedString]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_636_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_567_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_721_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_35_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_7_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToUint8Clamped]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_40_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberOrOddballToUint8Clamped]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_828_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_463_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_588_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_671_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedNumberToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_456_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedObjectToIndex]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_82_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedObjectToIndex]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_471_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiDecrement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_523_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiDecrement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_833_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiIncrement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_719_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiIncrement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_664_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiSizedInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_475_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiSizedInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_75_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_16_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_64_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_545_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_101_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_477_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_354_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagIntPtr]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_347_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagIntPtr]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_455_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagUint32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_591_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiTagUint32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_86_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiUntag]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_502_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedSmiUntag]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_207_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedUint32ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_722_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckedUint32ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_747_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CheckpointedJump]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_208_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConsStringMap]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_807_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConsStringMap]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_14_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConstantGapMove]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_533_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConstructForwardVarargs]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_291_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConstructForwardVarargs]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_178_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConstructWithSpread]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_51_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConstructWithSpread]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_331_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Construct]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_642_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Construct]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_832_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConvertHoleToUndefined]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_55_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConvertHoleToUndefined]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_363_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConvertReceiver]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_857_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ConvertReceiver]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_190_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateArrayLiteral]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_465_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateArrayLiteral]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_469_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateClosure]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_789_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateClosure]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_115_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateFastArrayElements]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_249_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateFastArrayElements]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_565_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateFunctionContext]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_352_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateFunctionContext]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_734_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateObjectLiteral]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_639_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateObjectLiteral]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_546_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateRegExpLiteral]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_234_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateRegExpLiteral]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_110_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateShallowArrayLiteral]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_182_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateShallowArrayLiteral]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_812_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateShallowObjectLiteral]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_168_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::CreateShallowObjectLiteral]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_874_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DeadValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_770_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DeadValue]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_288_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Dead]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_284_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DebugBreak]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_15_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DefineKeyedOwnGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_198_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DefineKeyedOwnGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_232_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DefineNamedOwnGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_581_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DefineNamedOwnGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_690_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DeleteProperty]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_611_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::DeleteProperty]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_223_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Deopt]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_801_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::EnsureWritableFastElements]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_255_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::EnsureWritableFastElements]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_12_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ExtendPropertiesBackingStore]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_95_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ExtendPropertiesBackingStore]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_659_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::FastCreateClosure]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_70_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::FastCreateClosure]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_404_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Abs]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_261_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Abs]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_869_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Add]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_837_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Add]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_421_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Compare]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_405_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Compare]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_410_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Constant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_538_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Constant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_295_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64CountLeadingZeros]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_843_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64CountLeadingZeros]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_41_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Divide]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_432_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Divide]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_755_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Exponentiate]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_379_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Exponentiate]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_589_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Ieee754Binary]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_368_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Ieee754Binary]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_459_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Ieee754Unary]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_49_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Ieee754Unary]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_842_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Max]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_811_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Max]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_345_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Min]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_8_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Min]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_825_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Modulus]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_42_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Modulus]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_579_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Multiply]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_395_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Multiply]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_809_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Negate]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_702_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Negate]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_751_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64RoundToFloat32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_453_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64RoundToFloat32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_859_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Round]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_580_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Round]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_620_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64SameValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_712_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64SameValue]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_362_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64SpeculateSafeAdd]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_741_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64SpeculateSafeAdd]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_658_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Sqrt]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_227_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Sqrt]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_766_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Subtract]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_211_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64Subtract]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_519_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToBoolean]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_612_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToBoolean]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_752_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToSilencedFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_490_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToSilencedFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_176_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_711_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToString]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_873_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToTagged]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_634_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToTagged]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_339_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToUint8Clamped]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_418_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Float64ToUint8Clamped]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_689_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ForInNext]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_560_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ForInNext]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_216_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ForInPrepare]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_829_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ForInPrepare]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_406_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::FulfillPromise]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_65_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::FunctionEntryStackCheck]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_206_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GapMove]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_313_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GeneratorRestoreRegister]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_185_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GeneratorRestoreRegister]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_281_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GeneratorStore]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_818_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericAdd]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_691_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericAdd]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_162_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseAnd]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_660_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseAnd]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_123_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseNot]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_860_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseNot]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_670_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseOr]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_735_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseOr]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_31_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseXor]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_700_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericBitwiseXor]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_601_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericDecrement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_796_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericDecrement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_737_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericDivide]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_367_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericDivide]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_653_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_500_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericEqual]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_661_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericExponentiate]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_756_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericExponentiate]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_584_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericGreaterThanOrEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_552_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericGreaterThanOrEqual]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_34_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericGreaterThan]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_393_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericGreaterThan]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_769_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericIncrement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_305_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericIncrement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_787_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericLessThanOrEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_165_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericLessThanOrEqual]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_113_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericLessThan]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_765_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericLessThan]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_872_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericModulus]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_167_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericModulus]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_849_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericMultiply]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_290_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericMultiply]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_586_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericNegate]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_398_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericNegate]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_121_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftLeft]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_554_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftLeft]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_861_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftRightLogical]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_680_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftRightLogical]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_507_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftRight]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_856_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericShiftRight]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_369_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericStrictEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_221_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericStrictEqual]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_273_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericSubtract]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_210_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GenericSubtract]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_343_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetContinuationPreservedEmbedderData]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_458_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetContinuationPreservedEmbedderData]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_3_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetIterator]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_447_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetIterator]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_557_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetKeyedGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_50_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetKeyedGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_594_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetSecondReturnedValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_78_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetSecondReturnedValue]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_599_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetTemplateObject]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_344_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::GetTemplateObject]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_299_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HandleNoHeapWritesInterrupt]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_738_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HasInPrototypeChain]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_473_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HasInPrototypeChain]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_333_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HeapConstant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_445_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HeapConstant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_5_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64Constant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_800_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64Constant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_819_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64IsUndefinedOrHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_205_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64IsUndefinedOrHole]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_665_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64ToTagged]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_239_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::HoleyFloat64ToTagged]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_727_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Identity]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_45_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Identity]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_492_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::InitialValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_224_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::InitialValue]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_450_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::InlinedAllocation]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_461_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::InlinedAllocation]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_396_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32AbsWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_122_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32AbsWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_145_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32AddWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_304_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32AddWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_774_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Add]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Add]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_652_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseAnd]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_214_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseAnd]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_116_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseNot]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_602_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseNot]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_376_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseOr]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_199_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseOr]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_577_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseXor]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_285_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32BitwiseXor]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_6_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Compare]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_696_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Compare]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_320_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Constant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_682_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Constant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_593_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32CountLeadingZeros]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_266_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32CountLeadingZeros]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_706_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32DecrementWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_383_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32DecrementWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_175_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Decrement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_646_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Decrement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_831_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32DivideWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_242_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32DivideWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_625_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Divide]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_120_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Divide]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_866_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32IncrementWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_341_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32IncrementWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_742_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Increment]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_494_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Increment]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_80_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ModulusWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_194_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ModulusWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_389_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32MultiplyOverflownBits]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_867_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32MultiplyOverflownBits]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_90_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32MultiplyWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_385_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32MultiplyWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_543_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Multiply]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_401_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Multiply]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_836_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32NegateWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_427_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32NegateWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_258_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftLeft]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_411_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftLeft]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_656_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftRightLogical]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_111_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftRightLogical]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_134_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftRight]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_730_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ShiftRight]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_356_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32SubtractWithOverflow]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_54_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32SubtractWithOverflow]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_204_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Subtract]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_555_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32Subtract]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_528_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToBoolean]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_419_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToBoolean]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_497_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToNumber]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_864_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToNumber]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_514_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_52_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToString]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_169_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToUint8Clamped]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_336_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Int32ToUint8Clamped]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_161_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrConstant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_618_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrConstant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_733_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrToBoolean]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_96_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrToBoolean]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_301_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrToNumber]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_23_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::IntPtrToNumber]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_128_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::JumpLoop]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_102_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Jump]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_846_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadContextSlotNoCells]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_615_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadContextSlotNoCells]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_57_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadContextSlot]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_422_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadContextSlot]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_647_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDataViewByteLength]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_228_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDataViewByteLength]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_505_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDataViewDataPointer]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_372_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDataViewDataPointer]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_537_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDictionaryField]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_187_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDictionaryField]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_280_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleConstantTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_810_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleConstantTypedArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_764_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleDataViewElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_386_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleDataViewElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_196_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_298_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadDoubleTypedArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_219_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadEnumCacheLength]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_489_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadEnumCacheLength]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_24_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFixedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_816_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFixedArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_585_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFixedDoubleArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_520_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFixedDoubleArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_195_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_309_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_563_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadGlobal]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_56_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadGlobal]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_279_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadHoleyFixedDoubleArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_425_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadHoleyFixedDoubleArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_732_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadInt32DataViewElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_705_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadInt32DataViewElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_355_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_854_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_827_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadNamedFromSuperGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_87_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadNamedFromSuperGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_243_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadNamedGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_830_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadNamedGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_58_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadSignedIntConstantTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_484_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadSignedIntConstantTypedArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_370_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadSignedIntTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_59_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadSignedIntTypedArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_468_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTaggedFieldByFieldIndex]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_821_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTaggedFieldByFieldIndex]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_310_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTaggedField]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_332_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTaggedField]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_595_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTypedArrayLength]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_269_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadTypedArrayLength]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_371_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUint32DataViewElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_650_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUint32DataViewElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_568_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUnsignedIntConstantTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_382_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUnsignedIntConstantTypedArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_366_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUnsignedIntTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_303_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LoadUnsignedIntTypedArrayElement]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_373_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LogicalNot]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_251_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::LogicalNot]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_158_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MajorGCForCompilerTesting]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_708_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MapPrototypeGetInt32Key]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_66_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MapPrototypeGetInt32Key]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_183_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MapPrototypeGet]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_18_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MapPrototypeGet]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_286_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MaybeGrowFastElements]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_799_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MaybeGrowFastElements]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_151_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MigrateMapIfNeeded]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_314_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::MigrateMapIfNeeded]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_76_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::NewConsString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_629_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::NewConsString]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_575_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::NumberToString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_725_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::NumberToString]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_247_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ObjectIsArray]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_736_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ObjectIsArray]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_342_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Phi]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_433_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Phi]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_160_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ProcessWasmArgument]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_267_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ProcessWasmArgument]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_544_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ReduceInterruptBudgetForLoop]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_10_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ReduceInterruptBudgetForReturn]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_758_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RegisterInput]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_213_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RegisterInput]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_147_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RestLength]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_759_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RestLength]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_408_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Retain]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_163_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Return]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_225_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ReturnedValue]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_114_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ReturnedValue]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_645_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RootConstant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_430_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::RootConstant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_698_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetContinuationPreservedEmbedderData]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_781_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetKeyedGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_481_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetKeyedGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_674_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetNamedGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_302_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetNamedGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_621_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetPendingMessage]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_349_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetPendingMessage]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_33_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetPrototypeHas]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_590_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SetPrototypeHas]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_287_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SmiConstant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_852_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SmiConstant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_271_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SmiToString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_440_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::SmiToString]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_118_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreContextSlotWithWriteBarrier]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_312_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreDoubleConstantTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_703_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreDoubleDataViewElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_553_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreDoubleTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_442_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFixedArrayElementNoWriteBarrier]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_130_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFixedArrayElementWithWriteBarrier]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_729_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFixedDoubleArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_697_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFixedDoubleArrayHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_189_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFixedHoleyDoubleArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_46_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFloat64ContextCell]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_701_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_679_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreGlobal]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_424_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreGlobal]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_548_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreInArrayLiteralGeneric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_813_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreInArrayLiteralGeneric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_485_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreInt32ContextCell]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_773_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreInt32DataViewElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_171_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_200_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreIntConstantTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_597_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreIntTypedArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_360_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreMap]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_403_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreSmiContextCell]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_632_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreTaggedFieldNoWriteBarrier]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_71_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreTaggedFieldWithWriteBarrier]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_687_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StoreTrustedPointerFieldWithWriteBarrier]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_328_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringAt]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_351_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringAt]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_429_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringConcat]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_359_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringConcat]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_88_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_753_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringEqual]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_294_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringIndexOf]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_535_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringIndexOf]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_527_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringLength]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_551_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringLength]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_43_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringLocaleCompareIntl]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_44_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringLocaleCompareIntl]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_106_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringSlice]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_539_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringSlice]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_850_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringSubstring]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_136_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::StringSubstring]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_540_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Switch]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_802_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedCountLeadingZeros]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_245_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedCountLeadingZeros]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_496_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_525_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedEqual]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_417_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedIndexConstant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_218_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedIndexConstant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_663_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedNotEqual]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_688_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TaggedNotEqual]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_229_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestInstanceOf]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_353_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestInstanceOf]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_559_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestTypeOf]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_256_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestTypeOf]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_637_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestUndetectable]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_762_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TestUndetectable]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_348_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ThrowIfNotCallable]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_105_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ThrowIfNotSuperConstructor]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_623_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ThrowReferenceErrorIfTdzHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_583_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ThrowSuperAlreadyCalledIfNotTdzHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_400_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ThrowSuperNotCalledIfTdzHole]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_202_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Throw]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_274_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToBooleanLogicalNot]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_244_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToBooleanLogicalNot]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_327_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToBoolean]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_746_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToBoolean]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_426_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToName]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_743_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToName]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_677_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToNumberOrNumeric]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_412_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToNumberOrNumeric]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_865_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToObject]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_686_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToObject]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_387_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToString]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_142_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::ToString]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_414_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TransitionAndStoreArrayElement]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_357_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TransitionElementsKindOrCheckMap]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_378_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TransitionElementsKind]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_498_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TransitionElementsKind]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_847_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Trap]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_215_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateCheckedNumberAsSafeIntToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_627_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateCheckedNumberAsSafeIntToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_617_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateCheckedNumberOrOddballToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_685_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateCheckedNumberOrOddballToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_217_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateFloat64AsSafeIntToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_237_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateFloat64AsSafeIntToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_487_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateFloat64ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_669_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateFloat64ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_841_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateHoleyFloat64AsSafeIntToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_276_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateHoleyFloat64AsSafeIntToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_2_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateHoleyFloat64ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_851_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateHoleyFloat64ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_131_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUint32ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_508_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUint32ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_776_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUnsafeNumberAsSafeIntToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_277_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUnsafeNumberAsSafeIntToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_462_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUnsafeNumberOrOddballToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_186_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TruncateUnsafeNumberOrOddballToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_571_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TrustedConstant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_125_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TrustedConstant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_710_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::TurbofanStaticAssert]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_330_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32Constant]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_745_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32Constant]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_119_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32ToNumber]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_785_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32ToNumber]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_308_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32ToUint8Clamped]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_844_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::Uint32ToUint8Clamped]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_233_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeFloat64ToHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_104_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeFloat64ToHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_676_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeFloat64ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_798_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeFloat64ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_784_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeHoleyFloat64ToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_380_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeHoleyFloat64ToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_853_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeHoleyFloat64ToInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_683_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeHoleyFloat64ToInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_150_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeInt32ToUint32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_124_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeInt32ToUint32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_782_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberOrOddballToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_768_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberOrOddballToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_624_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberOrOddballToHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_493_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberOrOddballToHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_566_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberToFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_61_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeNumberToFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_572_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_480_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_662_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagHoleyFloat64]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_806_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagHoleyFloat64]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_431_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagInt32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_240_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagInt32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_25_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagIntPtr]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_564_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagIntPtr]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_805_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagUint32]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_793_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiTagUint32]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_263_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiUntag]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_482_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnsafeSmiUntag]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_22_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnwrapStringWrapper]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_550_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UnwrapStringWrapper]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_89_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UpdateJSArrayLength]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_684_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::UpdateJSArrayLength]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_486_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::VirtualObject]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_817_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::VirtualObject]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_511_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::WeakMapPrototypeGet]".as_ptr(), _m_line: 847, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_763_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"ProcessResult v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::Process(NodeT *, const ProcessingState &) [NodeT = v8::internal::maglev::WeakMapPrototypeGet]".as_ptr(), _m_line: 945, _m_column: 42 });

pub static SOURCE_LOCATION_IMPL_144_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"auto v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)::(lambda)::operator()(DoubleRegister, RegisterState &) const".as_ptr(), _m_line: 1084, _m_column: 18 });

pub static SOURCE_LOCATION_IMPL_392_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"auto v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)::(lambda)::operator()(Register, RegisterState &) const".as_ptr(), _m_line: 1060, _m_column: 18 });

pub static SOURCE_LOCATION_IMPL_143_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = int, SourceT = int]".as_ptr(), _m_line: 405, _m_column: 12 });

pub static SOURCE_LOCATION_IMPL_513_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = int, SourceT = int]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_709_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = int, SourceT = v8::internal::Register]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_193_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = v8::internal::Register, SourceT = int]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_13_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = v8::internal::Register, SourceT = v8::internal::Register]".as_ptr(), _m_line: 405, _m_column: 12 });

pub static SOURCE_LOCATION_IMPL_315_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, ChainStartT = v8::internal::Register, SourceT = v8::internal::Register]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_250_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = int, SourceT = int]".as_ptr(), _m_line: 405, _m_column: 12 });

pub static SOURCE_LOCATION_IMPL_415_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = int, SourceT = int]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_778_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = int, SourceT = v8::internal::Register]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_815_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = v8::internal::Register, SourceT = int]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_619_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = v8::internal::Register, SourceT = v8::internal::Register]".as_ptr(), _m_line: 405, _m_column: 12 });

pub static SOURCE_LOCATION_IMPL_761_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, ChainStartT = v8::internal::Register, SourceT = v8::internal::Register]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_488_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = int, SourceT = int]".as_ptr(), _m_line: 405, _m_column: 12 });

pub static SOURCE_LOCATION_IMPL_166_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = int, SourceT = int]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_180_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = int, SourceT = v8::internal::XMMRegister]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_181_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = v8::internal::XMMRegister, SourceT = int]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_509_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = v8::internal::XMMRegister, SourceT = v8::internal::XMMRegister]".as_ptr(), _m_line: 405, _m_column: 12 });

pub static SOURCE_LOCATION_IMPL_152_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"bool v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::ContinueEmitMoveChain(ChainStartT, SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, ChainStartT = v8::internal::XMMRegister, SourceT = v8::internal::XMMRegister]".as_ptr(), _m_line: 419, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_845_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(),
    _m_function_name: c"bool v8::internal::maglev::MaglevCodeGenerator::EmitCode()".as_ptr(),
    _m_line: 1860,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_47_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(),
    _m_function_name: c"bool v8::internal::maglev::MaglevCodeGenerator::EmitDeopts()".as_ptr(),
    _m_line: 1939,
    _m_column: 6,
});

pub static SOURCE_LOCATION_IMPL_631_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(),
    _m_function_name: c"bool v8::internal::maglev::MaglevCodeGenerator::EmitDeopts()".as_ptr(),
    _m_line: 1964,
    _m_column: 6,
});

pub static SOURCE_LOCATION_IMPL_443_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ExceptionHandlerTrampolineBuilder::EmitMaterialisationsAndPushResults(const MoveVector &, bool) const".as_ptr(), _m_line: 689, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_561_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ExceptionHandlerTrampolineBuilder::EmitPopMaterialisedResults(const MoveVector &, bool, Register) const".as_ptr(), _m_line: 713, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_694_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ExceptionHandlerTrampolineBuilder::EmitTrampolineFor(NodeBase *)".as_ptr(), _m_line: 598, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_322_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ExceptionHandlerTrampolineBuilder::EmitTrampolineFor(NodeBase *)".as_ptr(), _m_line: 601, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_675_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ExceptionHandlerTrampolineBuilder::EmitTrampolineFor(NodeBase *)".as_ptr(), _m_line: 607, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_797_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)".as_ptr(), _m_line: 1013, _m_column: 16 });

pub static SOURCE_LOCATION_IMPL_437_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)".as_ptr(), _m_line: 1026, _m_column: 14 });

pub static SOURCE_LOCATION_IMPL_868_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)".as_ptr(), _m_line: 1069, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_358_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)".as_ptr(), _m_line: 978, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_740_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::MaglevCodeGeneratingNodeProcessor::EmitBlockEndGapMoves(UnconditionalControlNode *, const ProcessingState &)".as_ptr(), _m_line: 998, _m_column: 8 });

pub static SOURCE_LOCATION_IMPL_20_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, SourceT = int]".as_ptr(), _m_line: 392, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_681_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, SourceT = int]".as_ptr(), _m_line: 395, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_141_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, SourceT = v8::internal::Register]".as_ptr(), _m_line: 392, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_643_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = false, SourceT = v8::internal::Register]".as_ptr(), _m_line: 395, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_159_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, SourceT = int]".as_ptr(), _m_line: 392, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_63_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, SourceT = int]".as_ptr(), _m_line: 395, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_707_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, SourceT = v8::internal::Register]".as_ptr(), _m_line: 392, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_750_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::Register, true>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::Register, DecompressIfNeeded = true, SourceT = v8::internal::Register]".as_ptr(), _m_line: 395, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_648_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, SourceT = int]".as_ptr(), _m_line: 392, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_439_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, SourceT = int]".as_ptr(), _m_line: 395, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_435_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, SourceT = v8::internal::XMMRegister]".as_ptr(), _m_line: 392, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_384_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-code-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::(anonymous namespace)::ParallelMoveResolver<v8::internal::XMMRegister, false>::StartEmitMoveChain(SourceT) [RegisterT = v8::internal::XMMRegister, DecompressIfNeeded = false, SourceT = v8::internal::XMMRegister]".as_ptr(), _m_line: 395, _m_column: 10 });

pub static SOURCE_LOCATION_IMPL_252_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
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

pub static SOURCE_LOCATION_IMPL_413_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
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

pub static SOURCE_LOCATION_IMPL_466_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _m_function_name: c"auto v8::internal::maglev::CheckedInternalizedString::GenerateCode(MaglevAssembler *, const ProcessingState &)::(lambda)::operator()(MaglevAssembler *, ZoneLabelRef, CheckedInternalizedString *, Register, Register) const".as_ptr(), _m_line: 7337, _m_column: 18 });

pub static SOURCE_LOCATION_IMPL_155_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::CallKnownApiFunction::GenerateCallApiCallbackOptimizedInline(MaglevAssembler *, const ProcessingState &)".as_ptr(), _m_line: 7808, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_428_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::CallKnownApiFunction::GenerateCallApiCallbackOptimizedInline(MaglevAssembler *, const ProcessingState &)".as_ptr(), _m_line: 7827, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_212_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::CheckedInternalizedString::GenerateCode(MaglevAssembler *, const ProcessingState &)".as_ptr(), _m_line: 7314, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_83_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/maglev/maglev-ir.cc".as_ptr(), _m_function_name: c"void v8::internal::maglev::StoreContextSlotWithWriteBarrier::GenerateCode(MaglevAssembler *, const ProcessingState &)".as_ptr(), _m_line: 4526, _m_column: 6 });

pub static SOURCE_LOCATION_IMPL_573_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/maglev/x64/maglev-assembler-x64-inl.h".as_ptr(),
    _m_function_name: c"void v8::internal::maglev::MaglevAssembler::EmitEagerDeoptStress(Label *)".as_ptr(),
    _m_line: 1105,
    _m_column: 3,
});

pub static SOURCE_LOCATION_IMPL_81_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/profiler/profile-generator.cc".as_ptr(), _m_function_name: c"void v8::internal::CpuProfile::AddPath(base::TimeTicks, const ProfileStackTrace &, LineAndColumn, bool, base::TimeDelta, StateTag, EmbedderStateTag, const std::optional<uint64_t>, void *)".as_ptr(), _m_line: 679, _m_column: 18 });

pub static SOURCE_LOCATION_IMPL_127_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/profiler/tracing-cpu-profiler.cc".as_ptr(),
    _m_function_name: c"virtual void v8::internal::TracingCpuProfilerImpl::OnTraceDisabled()".as_ptr(),
    _m_line: 84,
    _m_column: 9,
});

pub static SOURCE_LOCATION_IMPL_633_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/regexp/x64/regexp-macro-assembler-x64.h".as_ptr(),
    _m_function_name: c"virtual void v8::internal::regexp::RegExpMacroAssemblerX64::RecordComment(std::string_view)"
        .as_ptr(),
    _m_line: 123,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_192_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/wasm/baseline/x64/liftoff-assembler-x64-inl.h".as_ptr(), _m_function_name: c"void v8::internal::wasm::LiftoffAssembler::PatchPrepareStackFrame(int, SafepointTableBuilder *, bool, size_t, size_t)".as_ptr(), _m_line: 303, _m_column: 3 });

pub static SOURCE_LOCATION_IMPL_397_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(), _m_function_name: c"virtual bool v8::internal::wasm::AsyncStreamingProcessor::ProcessFunctionBody(base::Vector<const uint8_t>, uint32_t)".as_ptr(), _m_line: 3209, _m_column: 66 });

pub static SOURCE_LOCATION_IMPL_838_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
    _m_function_name: c"void v8::internal::wasm::(anonymous namespace)::CompilationStateImpl::InitCompileJob()"
        .as_ptr(),
    _m_line: 3480,
    _m_column: 61,
});

pub static SOURCE_LOCATION_IMPL_156_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
    _m_function_name: c"void v8::internal::wasm::(anonymous namespace)::CompilationStateImpl::InitCompileJob()"
        .as_ptr(),
    _m_line: 3485,
    _m_column: 56,
});

pub static SOURCE_LOCATION_IMPL_326_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
    _m_function_name:
        c"void v8::internal::wasm::(anonymous namespace)::CompilationStateImpl::TriggerCachingAfterTimeout()".as_ptr(),
    _m_line: 4140,
    _m_column: 31,
});

pub static SOURCE_LOCATION_IMPL_775_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
    _m_function_name:
        c"void v8::internal::wasm::(anonymous namespace)::CompilationStateImpl::TriggerOutstandingCallbacks()".as_ptr(),
    _m_line: 4061,
    _m_column: 33,
});

pub static SOURCE_LOCATION_IMPL_268_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/module-compiler.cc".as_ptr(),
    _m_function_name: c"void v8::internal::wasm::AsyncCompileJob::StartBackgroundTask()".as_ptr(),
    _m_line: 2848,
    _m_column: 31,
});

pub static SOURCE_LOCATION_IMPL_293_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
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

pub static SOURCE_LOCATION_IMPL_92_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: c"../../src/wasm/module-decoder.cc".as_ptr(), _m_function_name: c"WasmError v8::internal::wasm::ValidateFunctions(const WasmModule *, WasmEnabledFeatures, base::Vector<const uint8_t>, WasmDetectedFeatures *)".as_ptr(), _m_line: 584, _m_column: 71 });

pub static SOURCE_LOCATION_IMPL_260_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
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

pub static SOURCE_LOCATION_IMPL_616_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/wasm-engine.cc".as_ptr(),
    _m_function_name:
        c"void v8::internal::wasm::WasmEngine::ClearWeakScriptHandle(Isolate *, std::unique_ptr<Address *>)".as_ptr(),
    _m_line: 572,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_265_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/wasm-engine.cc".as_ptr(),
    _m_function_name: c"void v8::internal::wasm::WasmEngine::LogCode(base::Vector<WasmCode *>)".as_ptr(),
    _m_line: 1421,
    _m_column: 13,
});

pub static SOURCE_LOCATION_IMPL_365_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/wasm-engine.cc".as_ptr(),
    _m_function_name: c"void v8::internal::wasm::WasmEngine::TriggerGC(int8_t)".as_ptr(),
    _m_line: 1971,
    _m_column: 51,
});

pub static SOURCE_LOCATION_IMPL_236_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: c"../../src/wasm/wasm-serialization.cc".as_ptr(),
    _m_function_name: c"void v8::internal::wasm::NativeModuleDeserializer::Read(Reader *)".as_ptr(),
    _m_line: 924,
    _m_column: 69,
});

impl source_location {
    #[inline]
    pub unsafe fn new() -> Self { Self { __ptr: std::ptr::null::<source_location_impl>() } }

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

pub trait ToValue_2<WeaknessPolicy>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ToValue<WeaknessPolicy>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait CallValue_3: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait CallValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait NextSkipHashTableHolesValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TryLookupOrderedHashTableIndexValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait CopyStringCharactersValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TieringBuiltinImplValue_3: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TieringBuiltinImplValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TieringBuiltinImplValue_2: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait CallValue_5: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait CallValue_4: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ExtractToFixedArrayValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ExtractToFixedArrayValue_2: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ExtractFixedArrayValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ExtractFixedArrayValue_3: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ExtractFixedArrayValue_2: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ExtractFixedDoubleArrayFillingHolesValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ExtractFixedDoubleArrayFillingHolesValue_2: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait CalculateNewElementsCapacityValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait CallValue_2: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait BuildFastLoopValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait CopyFixedArrayElementsValue_2: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait CopyFixedArrayElementsValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait LookupValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait LookupBinaryValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait LookupBinaryValue_2: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait LookupLinearValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait NameDictionaryLookupValue_3: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait NameDictionaryLookupValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait NameDictionaryLookupValue_4: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait NameDictionaryLookupValue_2: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait NameDictionaryLookupValue_5: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait RunValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait JumpToDeferredIfValue_2<Args0, Args1, Args2, Args3>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait JumpToDeferredIfValue_3<Args0, Args1, Args2, Args3, Args4>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait JumpToDeferredIfValue_4<Args0>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait JumpToDeferredIfValue<Args0, Args1, Args2>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait EmitEagerDeoptValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait EmitEagerDeoptIfValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait EmitEagerDeoptIfNotSmiValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait EmitEagerDeoptIfSmiValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ProcessValue_3: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ProcessValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ProcessValue_2: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ProcessValue_4: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ProcessValue_5: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ProcessValue_6: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ContinueEmitMoveChainValue_3<const DECOMPRESS_IF_NEEDED: bool>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ContinueEmitMoveChainValue_2<const DECOMPRESS_IF_NEEDED: bool>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ContinueEmitMoveChainValue<const DECOMPRESS_IF_NEEDED: bool, ChainStartT, SourceT>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ContinueEmitMoveChainValue_4<const DECOMPRESS_IF_NEEDED: bool>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ContinueEmitMoveChainValue_5<const DECOMPRESS_IF_NEEDED: bool>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait StartEmitMoveChainValue<const DECOMPRESS_IF_NEEDED: bool, SourceT>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait StartEmitMoveChainValue_2<const DECOMPRESS_IF_NEEDED: bool, SourceT>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TestDictionaryAllocationValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TestEntryToIndexValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TestNameDictionaryLookupValue_5: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TestNameDictionaryLookupValue_6: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TestNameDictionaryLookupValue_2: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TestNameDictionaryLookupValue_4: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TestNameDictionaryLookupValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TestNameDictionaryLookupValue_3: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait InterGenerationalPointerTestValue<Type2>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait TestRememberedSetInvalidationValue<To>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait CallOnForegroundThreadValue: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ConstructAtValue<A2>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait ConstructAtValue_2<_Args0, A2>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "unittests")]
impl ToValue_2<StrongCrossThreadPersistentPolicy> for Parent {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_597_VALUE
    }
}

#[cfg(feature = "unittests")]
impl ToValue_2<WeakCrossThreadPersistentPolicy> for Parent {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_113_VALUE
    }
}

#[cfg(feature = "unittests")]
impl ToValue<StrongPersistentPolicy> for Parent {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_14_VALUE
    }
}

#[cfg(feature = "unittests")]
impl ToValue<WeakPersistentPolicy> for Parent {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_366_VALUE
    }
}

#[cfg(feature = "builtins")]
impl CallValue_3 for OrderedHashMap {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_454_VALUE
    }
}

#[cfg(feature = "builtins")]
impl CallValue_3 for OrderedHashSet {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1338_VALUE }
}

#[cfg(feature = "builtins")]
impl CallValue for OrderedHashMap {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_809_VALUE
    }
}

#[cfg(feature = "builtins")]
impl CallValue for OrderedHashSet {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_817_VALUE
    }
}

#[cfg(feature = "builtins")]
impl NextSkipHashTableHolesValue for OrderedHashMap {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1547_VALUE }
}

#[cfg(feature = "builtins")]
impl NextSkipHashTableHolesValue for OrderedHashSet {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1140_VALUE }
}

#[cfg(feature = "builtins")]
impl TryLookupOrderedHashTableIndexValue for OrderedHashMap {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_957_VALUE }
}

#[cfg(feature = "builtins")]
impl TryLookupOrderedHashTableIndexValue for OrderedHashSet {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1996_VALUE }
}

#[cfg(feature = "builtins")]
impl CopyStringCharactersValue for RawPtrT {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_157_VALUE
    }
}

#[cfg(feature = "builtins")]
impl CopyStringCharactersValue for String {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_823_VALUE
    }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_3 for GenerateFunctionLogNextExecutionImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1451_VALUE }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue for GenerateFunctionLogNextExecutionImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1698_VALUE }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_2 for GenerateFunctionLogNextExecutionImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_2011_VALUE }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_3 for GenerateStartMaglevOptimizeJobImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1120_VALUE }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue for GenerateStartMaglevOptimizeJobImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_571_VALUE
    }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_2 for GenerateStartMaglevOptimizeJobImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_842_VALUE
    }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_3 for GenerateStartTurbofanOptimizeJobImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1732_VALUE }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue for GenerateStartTurbofanOptimizeJobImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1854_VALUE }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_2 for GenerateStartTurbofanOptimizeJobImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1403_VALUE }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_3 for GenerateOptimizeMaglevEagerImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_77_VALUE
    }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue for GenerateOptimizeMaglevEagerImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1154_VALUE }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_2 for GenerateOptimizeMaglevEagerImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_533_VALUE
    }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_3 for GenerateOptimizeTurbofanEagerImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_703_VALUE
    }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue for GenerateOptimizeTurbofanEagerImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1872_VALUE }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_2 for GenerateOptimizeTurbofanEagerImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_372_VALUE
    }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_3 for GenerateMarkLazyDeoptimizedImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1809_VALUE }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue for GenerateMarkLazyDeoptimizedImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1360_VALUE }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_2 for GenerateMarkLazyDeoptimizedImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1378_VALUE }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_3 for GenerateMarkReoptimizeLazyDeoptimizedImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_260_VALUE
    }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue for GenerateMarkReoptimizeLazyDeoptimizedImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_814_VALUE
    }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_2 for GenerateMarkReoptimizeLazyDeoptimizedImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_362_VALUE
    }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_3 for GenerateMarkFlushedImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_416_VALUE
    }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue for GenerateMarkFlushedImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1304_VALUE }
}

#[cfg(feature = "builtins")]
impl TieringBuiltinImplValue_2 for GenerateMarkFlushedImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1767_VALUE }
}

#[cfg(feature = "builtins")]
impl CallValue_5 for ObjectAssignAssemblerGenerateObjectAssignImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1347_VALUE }
}

#[cfg(feature = "builtins")]
impl CallValue_4 for ObjectAssignAssemblerGenerateObjectAssignImplClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1093_VALUE }
}

#[cfg(feature = "builtins")]
impl CallValue_5 for GenerateCloneObjectICClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1397_VALUE }
}

#[cfg(feature = "builtins")]
impl CallValue_4 for GenerateCloneObjectICClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_598_VALUE
    }
}

#[cfg(feature = "builtins")]
impl ExtractToFixedArrayValue for IntPtrT {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1032_VALUE }
}

#[cfg(feature = "builtins")]
impl ExtractToFixedArrayValue_2 for IntPtrT {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_146_VALUE
    }
}

#[cfg(feature = "builtins")]
impl ExtractToFixedArrayValue for Smi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_61_VALUE
    }
}

#[cfg(feature = "builtins")]
impl ExtractToFixedArrayValue_2 for Smi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1939_VALUE }
}

#[cfg(feature = "builtins")]
impl ExtractFixedArrayValue for IntPtrT {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1593_VALUE }
}

#[cfg(feature = "builtins")]
impl ExtractFixedArrayValue_3 for IntPtrT {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1337_VALUE }
}

#[cfg(feature = "builtins")]
impl ExtractFixedArrayValue_2 for IntPtrT {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1742_VALUE }
}

#[cfg(feature = "builtins")]
impl ExtractFixedArrayValue for Smi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1816_VALUE }
}

#[cfg(feature = "builtins")]
impl ExtractFixedArrayValue_3 for Smi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1438_VALUE }
}

#[cfg(feature = "builtins")]
impl ExtractFixedArrayValue_2 for Smi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_278_VALUE
    }
}

#[cfg(feature = "builtins")]
impl ExtractFixedDoubleArrayFillingHolesValue for IntPtrT {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1592_VALUE }
}

#[cfg(feature = "builtins")]
impl ExtractFixedDoubleArrayFillingHolesValue_2 for IntPtrT {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_830_VALUE
    }
}

#[cfg(feature = "builtins")]
impl ExtractFixedDoubleArrayFillingHolesValue for Smi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1110_VALUE }
}

#[cfg(feature = "builtins")]
impl ExtractFixedDoubleArrayFillingHolesValue_2 for Smi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_168_VALUE
    }
}

#[cfg(feature = "builtins")]
impl CalculateNewElementsCapacityValue for IntPtrT {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1910_VALUE }
}

#[cfg(feature = "builtins")]
impl CalculateNewElementsCapacityValue for Smi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1869_VALUE }
}

#[cfg(feature = "builtins")]
impl CallValue_2 for DescriptorArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1718_VALUE }
}

#[cfg(feature = "builtins")]
impl CallValue_2 for TransitionArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_301_VALUE
    }
}

#[cfg(feature = "builtins")]
impl BuildFastLoopValue for IntPtrT {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_226_VALUE
    }
}

#[cfg(feature = "builtins")]
impl BuildFastLoopValue for RawPtrT {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1909_VALUE }
}

#[cfg(feature = "builtins")]
impl BuildFastLoopValue for UintPtrT {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1501_VALUE }
}

#[cfg(feature = "builtins")]
impl CopyFixedArrayElementsValue_2 for IntPtrT {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1480_VALUE }
}

#[cfg(feature = "builtins")]
impl CopyFixedArrayElementsValue for IntPtrT {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1323_VALUE }
}

#[cfg(feature = "builtins")]
impl CopyFixedArrayElementsValue_2 for Smi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1247_VALUE }
}

#[cfg(feature = "builtins")]
impl CopyFixedArrayElementsValue for Smi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1111_VALUE }
}

#[cfg(feature = "builtins")]
impl LookupValue for DescriptorArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_280_VALUE
    }
}

#[cfg(feature = "builtins")]
impl LookupValue for TransitionArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_265_VALUE
    }
}

#[cfg(feature = "builtins")]
impl LookupBinaryValue for DescriptorArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1321_VALUE }
}

#[cfg(feature = "builtins")]
impl LookupBinaryValue_2 for DescriptorArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_180_VALUE
    }
}

#[cfg(feature = "builtins")]
impl LookupBinaryValue for TransitionArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_663_VALUE
    }
}

#[cfg(feature = "builtins")]
impl LookupBinaryValue_2 for TransitionArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1604_VALUE }
}

#[cfg(feature = "builtins")]
impl LookupLinearValue for DescriptorArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_725_VALUE
    }
}

#[cfg(feature = "builtins")]
impl LookupLinearValue for TransitionArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1838_VALUE }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_3 for GlobalDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1574_VALUE }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue for GlobalDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1122_VALUE }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_4 for GlobalDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_476_VALUE
    }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_2 for GlobalDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_589_VALUE
    }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_5 for GlobalDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_467_VALUE
    }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_3 for NameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_263_VALUE
    }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue for NameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1810_VALUE }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_4 for NameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_986_VALUE }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_2 for NameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1298_VALUE }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_5 for NameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1165_VALUE }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_3 for NameToIndexHashTable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1504_VALUE }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue for NameToIndexHashTable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1878_VALUE }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_4 for NameToIndexHashTable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1390_VALUE }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_2 for NameToIndexHashTable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1776_VALUE }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_5 for NameToIndexHashTable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_753_VALUE
    }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_3 for SimpleNameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1383_VALUE }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue for SimpleNameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_95_VALUE
    }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_4 for SimpleNameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_449_VALUE
    }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_2 for SimpleNameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_1775_VALUE }
}

#[cfg(feature = "builtins")]
impl NameDictionaryLookupValue_5 for SimpleNameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_432_VALUE
    }
}

impl RunValue for ClearWeaknessProcessor {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_534_VALUE }
}

impl RunValue for ComputeWeaknessProcessor {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_522_VALUE }
}

impl JumpToDeferredIfValue_2<*mut ZoneLabelRef, *mut Register, *mut Register, *mut RegisterSnapshot>
    for EnsureWritableFastElementsClosure
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_640_VALUE }
}

impl JumpToDeferredIfValue_2<*mut ZoneLabelRef, *mut FunctionEntryStackCheck, *mut Builtin, *const i32>
    for FunctionEntryStackCheckGenerateCodeClosure
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_36_VALUE }
}

impl JumpToDeferredIfValue_2<*mut Register, *mut Register, *mut LoadContextSlot, *mut ZoneLabelRef>
    for LoadContextSlotGenerateCodeClosure
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_530_VALUE }
}

impl JumpToDeferredIfValue_3<ObjectConversion, *mut Register, *mut Register, *mut ToNumberOrNumeric, *mut ZoneLabelRef>
    for ToNumberOrNumericGenerateCodeClosure
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_222_VALUE }
}

impl JumpToDeferredIfValue_4<*mut ThrowReferenceErrorIfTdzHole> for ThrowReferenceErrorIfTdzHoleGenerateCodeClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_779_VALUE }
}

impl JumpToDeferredIfValue_4<*mut ThrowSuperNotCalledIfTdzHole> for ThrowSuperNotCalledIfTdzHoleGenerateCodeClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_517_VALUE }
}

impl JumpToDeferredIfValue_4<*mut ThrowSuperAlreadyCalledIfNotTdzHole>
    for ThrowSuperAlreadyCalledIfNotTdzHoleGenerateCodeClosure
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_695_VALUE }
}

impl JumpToDeferredIfValue_3<*mut RegisterSnapshot, *mut ZoneLabelRef, *mut Register, *mut Register, *mut Register>
    for StringFromCharCodeClosure
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_38_VALUE }
}

impl JumpToDeferredIfValue<*mut XMMRegister, *mut Register, *mut ZoneLabelRef> for TruncateDoubleToInt32Closure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_531_VALUE }
}

impl JumpToDeferredIfValue<*mut ZoneLabelRef, *mut ZoneLabelRef, *mut Register> for Int32DivideGenerateCodeClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_416_VALUE }
}

impl JumpToDeferredIfValue<*mut ZoneLabelRef, *mut Register, *mut Int32ModulusWithOverflow>
    for Int32ModulusWithOverflowGenerateCodeClosure
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_858_VALUE }
}

impl JumpToDeferredIfValue_2<*mut ZoneLabelRef, *mut Register, *mut Register, *mut Int32ModulusWithOverflow>
    for Int32ModulusWithOverflowGenerateCodeClosure_2
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_423_VALUE }
}

impl JumpToDeferredIfValue<*mut ZoneLabelRef, *mut Register, *mut Int32DivideWithOverflow>
    for Int32DivideWithOverflowGenerateCodeClosure
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_72_VALUE }
}

impl JumpToDeferredIfValue_3<*mut RegisterSnapshot, *mut Register, Builtin, *mut i32, *mut ZoneLabelRef>
    for Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_146_VALUE }
}

impl JumpToDeferredIfValue_3<*mut RegisterSnapshot, *mut Register, Builtin, *mut Register, *mut ZoneLabelRef>
    for Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_335_VALUE }
}

impl JumpToDeferredIfValue<*mut ZoneLabelRef, *mut *mut Node, *mut ReduceInterruptBudgetType>
    for Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_515_VALUE }
}

impl EmitEagerDeoptValue for CheckValueEqualsString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_526_VALUE }
}

impl EmitEagerDeoptValue for Deopt {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_470_VALUE }
}

impl EmitEagerDeoptValue for Int32DivideWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_32_VALUE }
}

impl EmitEagerDeoptValue for Int32ModulusWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_329_VALUE }
}

impl EmitEagerDeoptValue for ReduceInterruptBudgetForLoop {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_177_VALUE }
}

impl EmitEagerDeoptValue for TransitionElementsKindOrCheckMap {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_510_VALUE }
}

impl EmitEagerDeoptIfValue for CheckJSDataViewBounds {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_74_VALUE }
}

impl EmitEagerDeoptIfValue for CheckNotHole {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_479_VALUE }
}

impl EmitEagerDeoptIfValue for CheckNotUndefined {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_48_VALUE }
}

impl EmitEagerDeoptIfValue for CheckNumber {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_374_VALUE }
}

impl EmitEagerDeoptIfValue for CheckTypedArrayValid {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_574_VALUE }
}

impl EmitEagerDeoptIfValue for CheckUint32IsSmi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_253_VALUE }
}

impl EmitEagerDeoptIfValue for CheckValueEqualsString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_292_VALUE }
}

impl EmitEagerDeoptIfValue for CheckedIntPtrToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_596_VALUE }
}

impl EmitEagerDeoptIfValue for Int32AbsWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_338_VALUE }
}

impl EmitEagerDeoptIfValue for Int32AddWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_808_VALUE }
}

impl EmitEagerDeoptIfValue for Int32DecrementWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_605_VALUE }
}

impl EmitEagerDeoptIfValue for Int32DivideWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_39_VALUE }
}

impl EmitEagerDeoptIfValue for Int32IncrementWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_767_VALUE }
}

impl EmitEagerDeoptIfValue for Int32ModulusWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_235_VALUE }
}

impl EmitEagerDeoptIfValue for Int32MultiplyWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_607_VALUE }
}

impl EmitEagerDeoptIfValue for Int32NegateWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_444_VALUE }
}

impl EmitEagerDeoptIfValue for Int32SubtractWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_672_VALUE }
}

impl EmitEagerDeoptIfNotSmiValue for CheckSmi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_262_VALUE }
}

impl EmitEagerDeoptIfNotSmiValue for CheckedSmiUntag {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_699_VALUE }
}

impl EmitEagerDeoptIfSmiValue for CheckHeapObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_381_VALUE }
}

impl EmitEagerDeoptIfSmiValue for CheckInstanceType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_300_VALUE }
}

impl EmitEagerDeoptIfSmiValue for CheckJSReceiverOrNullOrUndefined {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_871_VALUE }
}

impl EmitEagerDeoptIfSmiValue for CheckMapsWithMigrationAndDeopt {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_673_VALUE }
}

impl EmitEagerDeoptIfSmiValue for CheckMapsWithMigration {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_536_VALUE }
}

impl EmitEagerDeoptIfSmiValue for CheckMaps {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_704_VALUE }
}

impl EmitEagerDeoptIfSmiValue for CheckStringOrOddball {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_321_VALUE }
}

impl EmitEagerDeoptIfSmiValue for CheckStringOrStringWrapper {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_154_VALUE }
}

impl EmitEagerDeoptIfSmiValue for CheckString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_21_VALUE }
}

impl EmitEagerDeoptIfSmiValue for CheckSymbol {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_716_VALUE }
}

impl EmitEagerDeoptIfSmiValue for CheckValueEqualsString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_839_VALUE }
}

impl EmitEagerDeoptIfSmiValue for CheckedInternalizedString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_862_VALUE }
}

impl EmitEagerDeoptIfSmiValue for MaybeGrowFastElements {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_451_VALUE }
}

impl ProcessValue_3 for Abort {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_296_VALUE }
}

impl ProcessValue for AllocateElementsArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_278_VALUE }
}

impl ProcessValue_2 for AllocateElementsArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_91_VALUE }
}

impl ProcessValue for AllocationBlock {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_173_VALUE }
}

impl ProcessValue_2 for AllocationBlock {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_472_VALUE }
}

impl ProcessValue for ArgumentsElements {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_668_VALUE }
}

impl ProcessValue_2 for ArgumentsElements {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_28_VALUE }
}

impl ProcessValue for ArgumentsLength {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_870_VALUE }
}

impl ProcessValue_2 for ArgumentsLength {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_587_VALUE }
}

impl ProcessValue_3 for AssertEscapeAnalysisElided {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_667_VALUE }
}

impl ProcessValue_3 for AssertInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_760_VALUE }
}

impl ProcessValue_3 for AssertPeeled {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_394_VALUE }
}

impl ProcessValue_3 for AssertRangeFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_248_VALUE }
}

impl ProcessValue_3 for AssertRangeInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_264_VALUE }
}

impl ProcessValue_3 for AssumeMap {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_724_VALUE }
}

impl ProcessValue_3 for AssumeType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_467_VALUE }
}

impl ProcessValue for BigIntBinaryOperation {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_259_VALUE }
}

impl ProcessValue_2 for BigIntBinaryOperation {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_209_VALUE }
}

impl ProcessValue for BigIntCompare {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_197_VALUE }
}

impl ProcessValue_2 for BigIntCompare {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_289_VALUE }
}

impl ProcessValue for BigIntNegate {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_323_VALUE }
}

impl ProcessValue_2 for BigIntNegate {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_604_VALUE }
}

impl ProcessValue_4 for BranchIfFloat64Compare {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_77_VALUE }
}

impl ProcessValue_4 for BranchIfFloat64IsHole {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_164_VALUE }
}

impl ProcessValue_4 for BranchIfFloat64IsUndefinedOrHole {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_452_VALUE }
}

impl ProcessValue_4 for BranchIfFloat64ToBooleanTrue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_436_VALUE }
}

impl ProcessValue_4 for BranchIfHoleyFloat64ToBooleanTrue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_37_VALUE }
}

impl ProcessValue_4 for BranchIfInt32BitwiseAndNonZero {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_630_VALUE }
}

impl ProcessValue_4 for BranchIfInt32Compare {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_826_VALUE }
}

impl ProcessValue_4 for BranchIfInt32ToBooleanTrue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_532_VALUE }
}

impl ProcessValue_4 for BranchIfIntPtrToBooleanTrue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_464_VALUE }
}

impl ProcessValue_4 for BranchIfJSReceiver {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_257_VALUE }
}

impl ProcessValue_4 for BranchIfReferenceEqual {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_100_VALUE }
}

impl ProcessValue_4 for BranchIfRootConstant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_713_VALUE }
}

impl ProcessValue_4 for BranchIfSmi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_241_VALUE }
}

impl ProcessValue_4 for BranchIfToBooleanTrue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_626_VALUE }
}

impl ProcessValue_4 for BranchIfTypedArrayBounds {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_73_VALUE }
}

impl ProcessValue_4 for BranchIfUint32Compare {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_549_VALUE }
}

impl ProcessValue_4 for BranchIfUndefinedOrNull {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_133_VALUE }
}

impl ProcessValue_4 for BranchIfUndetectable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_132_VALUE }
}

impl ProcessValue for BuiltinStringFromCharCode {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_570_VALUE }
}

impl ProcessValue_2 for BuiltinStringFromCharCode {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_495_VALUE }
}

impl ProcessValue for BuiltinStringPrototypeCharCodeOrCodePointAt {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_518_VALUE }
}

impl ProcessValue_2 for BuiltinStringPrototypeCharCodeOrCodePointAt {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_420_VALUE }
}

impl ProcessValue for CallBuiltin {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_728_VALUE }
}

impl ProcessValue_2 for CallBuiltin {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_542_VALUE }
}

impl ProcessValue for CallForwardVarargs {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_307_VALUE }
}

impl ProcessValue_2 for CallForwardVarargs {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_108_VALUE }
}

impl ProcessValue for CallKnownApiFunction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_788_VALUE }
}

impl ProcessValue_2 for CallKnownApiFunction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_137_VALUE }
}

impl ProcessValue for CallKnownBuiltin {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_613_VALUE }
}

impl ProcessValue_2 for CallKnownBuiltin {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_93_VALUE }
}

impl ProcessValue for CallKnownJSFunction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_62_VALUE }
}

impl ProcessValue_2 for CallKnownJSFunction {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_723_VALUE }
}

impl ProcessValue for CallRuntime {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_678_VALUE }
}

impl ProcessValue_2 for CallRuntime {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_483_VALUE }
}

impl ProcessValue for CallSelf {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_319_VALUE }
}

impl ProcessValue_2 for CallSelf {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_576_VALUE }
}

impl ProcessValue for CallWithArrayLike {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_772_VALUE }
}

impl ProcessValue_2 for CallWithArrayLike {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_117_VALUE }
}

impl ProcessValue for CallWithSpread {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_529_VALUE }
}

impl ProcessValue_2 for CallWithSpread {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_720_VALUE }
}

impl ProcessValue for Call {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_718_VALUE }
}

impl ProcessValue_2 for Call {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_651_VALUE }
}

impl ProcessValue for ChangeFloat64ToHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_402_VALUE }
}

impl ProcessValue_2 for ChangeFloat64ToHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_504_VALUE }
}

impl ProcessValue for ChangeInt32ToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_434_VALUE }
}

impl ProcessValue_2 for ChangeInt32ToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_334_VALUE }
}

impl ProcessValue for ChangeInt32ToHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_783_VALUE }
}

impl ProcessValue_2 for ChangeInt32ToHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_822_VALUE }
}

impl ProcessValue for ChangeIntPtrToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_26_VALUE }
}

impl ProcessValue_2 for ChangeIntPtrToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_693_VALUE }
}

impl ProcessValue for ChangeUint32ToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_848_VALUE }
}

impl ProcessValue_2 for ChangeUint32ToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_85_VALUE }
}

impl ProcessValue for ChangeUint32ToHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_606_VALUE }
}

impl ProcessValue_2 for ChangeUint32ToHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_556_VALUE }
}

impl ProcessValue_3 for CheckCacheIndicesNotCleared {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_834_VALUE }
}

impl ProcessValue for CheckConstructResult {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_786_VALUE }
}

impl ProcessValue_2 for CheckConstructResult {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_270_VALUE }
}

impl ProcessValue for CheckDerivedConstructResult {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_203_VALUE }
}

impl ProcessValue_2 for CheckDerivedConstructResult {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_609_VALUE }
}

impl ProcessValue_3 for CheckDetectableCallable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_172_VALUE }
}

impl ProcessValue_3 for CheckDynamicValue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_814_VALUE }
}

impl ProcessValue_3 for CheckFloat64IsSmi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_4_VALUE }
}

impl ProcessValue_3 for CheckFloat64SameValue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_641_VALUE }
}

impl ProcessValue_3 for CheckHeapObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_84_VALUE }
}

impl ProcessValue_3 for CheckHoleyFloat64IsSmi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_610_VALUE }
}

impl ProcessValue_3 for CheckHoleyFloat64NotHoleOrUndefined {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_499_VALUE }
}

impl ProcessValue_3 for CheckHomomorphicMap {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_361_VALUE }
}

impl ProcessValue_3 for CheckInstanceType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_863_VALUE }
}

impl ProcessValue_3 for CheckInt32Condition {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_179_VALUE }
}

impl ProcessValue_3 for CheckInt32IsSmi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_184_VALUE }
}

impl ProcessValue_3 for CheckIntPtrIsSmi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_60_VALUE }
}

impl ProcessValue_3 for CheckJSDataViewBounds {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_804_VALUE }
}

impl ProcessValue_3 for CheckJSReceiverOrNullOrUndefined {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_582_VALUE }
}

impl ProcessValue_3 for CheckMaglevType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_27_VALUE }
}

impl ProcessValue_3 for CheckMapsWithAlreadyLoadedMap {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_99_VALUE }
}

impl ProcessValue_3 for CheckMapsWithMigrationAndDeopt {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_622_VALUE }
}

impl ProcessValue_3 for CheckMapsWithMigration {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_460_VALUE }
}

impl ProcessValue_3 for CheckMaps {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_126_VALUE }
}

impl ProcessValue_3 for CheckNotHole {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_503_VALUE }
}

impl ProcessValue_3 for CheckNotUndefined {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_98_VALUE }
}

impl ProcessValue_3 for CheckNumber {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_311_VALUE }
}

impl ProcessValue_3 for CheckSmi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_547_VALUE }
}

impl ProcessValue_3 for CheckStringOrOddball {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_795_VALUE }
}

impl ProcessValue_3 for CheckStringOrStringWrapper {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_603_VALUE }
}

impl ProcessValue_3 for CheckString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_318_VALUE }
}

impl ProcessValue_3 for CheckSymbol {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_840_VALUE }
}

impl ProcessValue_3 for CheckTypedArrayBounds {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_69_VALUE }
}

impl ProcessValue_3 for CheckTypedArrayValid {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_820_VALUE }
}

impl ProcessValue_3 for CheckUint32IsSmi {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_148_VALUE }
}

impl ProcessValue_3 for CheckValueEqualsInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_562_VALUE }
}

impl ProcessValue_3 for CheckValueEqualsString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_201_VALUE }
}

impl ProcessValue_3 for CheckValue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_441_VALUE }
}

impl ProcessValue for CheckedFloat64ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_149_VALUE }
}

impl ProcessValue_2 for CheckedFloat64ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_757_VALUE }
}

impl ProcessValue for CheckedFloat64ToSmiSizedInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_476_VALUE }
}

impl ProcessValue_2 for CheckedFloat64ToSmiSizedInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_506_VALUE }
}

impl ProcessValue for CheckedFloat64ToUint32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_457_VALUE }
}

impl ProcessValue_2 for CheckedFloat64ToUint32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_666_VALUE }
}

impl ProcessValue for CheckedHoleyFloat64ToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_191_VALUE }
}

impl ProcessValue_2 for CheckedHoleyFloat64ToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_94_VALUE }
}

impl ProcessValue for CheckedHoleyFloat64ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_272_VALUE }
}

impl ProcessValue_2 for CheckedHoleyFloat64ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_726_VALUE }
}

impl ProcessValue for CheckedHoleyFloat64ToSmiSizedInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_170_VALUE }
}

impl ProcessValue_2 for CheckedHoleyFloat64ToSmiSizedInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_226_VALUE }
}

impl ProcessValue for CheckedHoleyFloat64ToUint32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_777_VALUE }
}

impl ProcessValue_2 for CheckedHoleyFloat64ToUint32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_377_VALUE }
}

impl ProcessValue for CheckedInt32ToUint32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_275_VALUE }
}

impl ProcessValue_2 for CheckedInt32ToUint32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_157_VALUE }
}

impl ProcessValue for CheckedIntPtrToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_569_VALUE }
}

impl ProcessValue_2 for CheckedIntPtrToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_478_VALUE }
}

impl ProcessValue for CheckedIntPtrToUint32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_608_VALUE }
}

impl ProcessValue_2 for CheckedIntPtrToUint32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_306_VALUE }
}

impl ProcessValue for CheckedInternalizedString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_794_VALUE }
}

impl ProcessValue_2 for CheckedInternalizedString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_754_VALUE }
}

impl ProcessValue for CheckedNumberOrOddballToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_636_VALUE }
}

impl ProcessValue_2 for CheckedNumberOrOddballToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_567_VALUE }
}

impl ProcessValue for CheckedNumberOrOddballToHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_721_VALUE }
}

impl ProcessValue_2 for CheckedNumberOrOddballToHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_35_VALUE }
}

impl ProcessValue for CheckedNumberOrOddballToUint8Clamped {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_7_VALUE }
}

impl ProcessValue_2 for CheckedNumberOrOddballToUint8Clamped {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_40_VALUE }
}

impl ProcessValue for CheckedNumberToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_828_VALUE }
}

impl ProcessValue_2 for CheckedNumberToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_463_VALUE }
}

impl ProcessValue for CheckedNumberToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_588_VALUE }
}

impl ProcessValue_2 for CheckedNumberToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_671_VALUE }
}

impl ProcessValue for CheckedObjectToIndex {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_456_VALUE }
}

impl ProcessValue_2 for CheckedObjectToIndex {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_82_VALUE }
}

impl ProcessValue for CheckedSmiDecrement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_471_VALUE }
}

impl ProcessValue_2 for CheckedSmiDecrement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_523_VALUE }
}

impl ProcessValue for CheckedSmiIncrement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_833_VALUE }
}

impl ProcessValue_2 for CheckedSmiIncrement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_719_VALUE }
}

impl ProcessValue for CheckedSmiSizedInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_664_VALUE }
}

impl ProcessValue_2 for CheckedSmiSizedInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_475_VALUE }
}

impl ProcessValue for CheckedSmiTagFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_75_VALUE }
}

impl ProcessValue_2 for CheckedSmiTagFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_16_VALUE }
}

impl ProcessValue for CheckedSmiTagHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_64_VALUE }
}

impl ProcessValue_2 for CheckedSmiTagHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_545_VALUE }
}

impl ProcessValue for CheckedSmiTagInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_101_VALUE }
}

impl ProcessValue_2 for CheckedSmiTagInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_477_VALUE }
}

impl ProcessValue for CheckedSmiTagIntPtr {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_354_VALUE }
}

impl ProcessValue_2 for CheckedSmiTagIntPtr {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_347_VALUE }
}

impl ProcessValue for CheckedSmiTagUint32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_455_VALUE }
}

impl ProcessValue_2 for CheckedSmiTagUint32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_591_VALUE }
}

impl ProcessValue for CheckedSmiUntag {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_86_VALUE }
}

impl ProcessValue_2 for CheckedSmiUntag {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_502_VALUE }
}

impl ProcessValue for CheckedUint32ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_207_VALUE }
}

impl ProcessValue_2 for CheckedUint32ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_722_VALUE }
}

impl ProcessValue_5 for CheckpointedJump {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_747_VALUE }
}

impl ProcessValue for ConsStringMap {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_208_VALUE }
}

impl ProcessValue_2 for ConsStringMap {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_807_VALUE }
}

impl ProcessValue_3 for ConstantGapMove {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_14_VALUE }
}

impl ProcessValue for ConstructForwardVarargs {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_533_VALUE }
}

impl ProcessValue_2 for ConstructForwardVarargs {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_291_VALUE }
}

impl ProcessValue for ConstructWithSpread {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_178_VALUE }
}

impl ProcessValue_2 for ConstructWithSpread {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_51_VALUE }
}

impl ProcessValue for Construct {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_331_VALUE }
}

impl ProcessValue_2 for Construct {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_642_VALUE }
}

impl ProcessValue for ConvertHoleToUndefined {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_832_VALUE }
}

impl ProcessValue_2 for ConvertHoleToUndefined {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_55_VALUE }
}

impl ProcessValue for ConvertReceiver {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_363_VALUE }
}

impl ProcessValue_2 for ConvertReceiver {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_857_VALUE }
}

impl ProcessValue for CreateArrayLiteral {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_190_VALUE }
}

impl ProcessValue_2 for CreateArrayLiteral {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_465_VALUE }
}

impl ProcessValue for CreateClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_469_VALUE }
}

impl ProcessValue_2 for CreateClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_789_VALUE }
}

impl ProcessValue for CreateFastArrayElements {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_115_VALUE }
}

impl ProcessValue_2 for CreateFastArrayElements {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_249_VALUE }
}

impl ProcessValue for CreateFunctionContext {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_565_VALUE }
}

impl ProcessValue_2 for CreateFunctionContext {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_352_VALUE }
}

impl ProcessValue for CreateObjectLiteral {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_734_VALUE }
}

impl ProcessValue_2 for CreateObjectLiteral {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_639_VALUE }
}

impl ProcessValue for CreateRegExpLiteral {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_546_VALUE }
}

impl ProcessValue_2 for CreateRegExpLiteral {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_234_VALUE }
}

impl ProcessValue for CreateShallowArrayLiteral {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_110_VALUE }
}

impl ProcessValue_2 for CreateShallowArrayLiteral {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_182_VALUE }
}

impl ProcessValue for CreateShallowObjectLiteral {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_812_VALUE }
}

impl ProcessValue_2 for CreateShallowObjectLiteral {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_168_VALUE }
}

impl ProcessValue for DeadValue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_874_VALUE }
}

impl ProcessValue_2 for DeadValue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_770_VALUE }
}

impl ProcessValue_3 for Dead {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_288_VALUE }
}

impl ProcessValue_3 for DebugBreak {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_284_VALUE }
}

impl ProcessValue for DefineKeyedOwnGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_15_VALUE }
}

impl ProcessValue_2 for DefineKeyedOwnGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_198_VALUE }
}

impl ProcessValue for DefineNamedOwnGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_232_VALUE }
}

impl ProcessValue_2 for DefineNamedOwnGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_581_VALUE }
}

impl ProcessValue for DeleteProperty {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_690_VALUE }
}

impl ProcessValue_2 for DeleteProperty {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_611_VALUE }
}

impl ProcessValue_3 for Deopt {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_223_VALUE }
}

impl ProcessValue for EnsureWritableFastElements {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_801_VALUE }
}

impl ProcessValue_2 for EnsureWritableFastElements {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_255_VALUE }
}

impl ProcessValue for ExtendPropertiesBackingStore {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_12_VALUE }
}

impl ProcessValue_2 for ExtendPropertiesBackingStore {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_95_VALUE }
}

impl ProcessValue for FastCreateClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_659_VALUE }
}

impl ProcessValue_2 for FastCreateClosure {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_70_VALUE }
}

impl ProcessValue for Float64Abs {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_404_VALUE }
}

impl ProcessValue_2 for Float64Abs {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_261_VALUE }
}

impl ProcessValue for Float64Add {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_869_VALUE }
}

impl ProcessValue_2 for Float64Add {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_837_VALUE }
}

impl ProcessValue for Float64Compare {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_421_VALUE }
}

impl ProcessValue_2 for Float64Compare {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_405_VALUE }
}

impl ProcessValue for Float64Constant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_410_VALUE }
}

impl ProcessValue_2 for Float64Constant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_538_VALUE }
}

impl ProcessValue for Float64CountLeadingZeros {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_295_VALUE }
}

impl ProcessValue_2 for Float64CountLeadingZeros {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_843_VALUE }
}

impl ProcessValue for Float64Divide {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_41_VALUE }
}

impl ProcessValue_2 for Float64Divide {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_432_VALUE }
}

impl ProcessValue for Float64Exponentiate {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_755_VALUE }
}

impl ProcessValue_2 for Float64Exponentiate {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_379_VALUE }
}

impl ProcessValue for Float64Ieee754Binary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_589_VALUE }
}

impl ProcessValue_2 for Float64Ieee754Binary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_368_VALUE }
}

impl ProcessValue for Float64Ieee754Unary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_459_VALUE }
}

impl ProcessValue_2 for Float64Ieee754Unary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_49_VALUE }
}

impl ProcessValue for Float64Max {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_842_VALUE }
}

impl ProcessValue_2 for Float64Max {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_811_VALUE }
}

impl ProcessValue for Float64Min {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_345_VALUE }
}

impl ProcessValue_2 for Float64Min {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_8_VALUE }
}

impl ProcessValue for Float64Modulus {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_825_VALUE }
}

impl ProcessValue_2 for Float64Modulus {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_42_VALUE }
}

impl ProcessValue for Float64Multiply {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_579_VALUE }
}

impl ProcessValue_2 for Float64Multiply {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_395_VALUE }
}

impl ProcessValue for Float64Negate {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_809_VALUE }
}

impl ProcessValue_2 for Float64Negate {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_702_VALUE }
}

impl ProcessValue for Float64RoundToFloat32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_751_VALUE }
}

impl ProcessValue_2 for Float64RoundToFloat32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_453_VALUE }
}

impl ProcessValue for Float64Round {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_859_VALUE }
}

impl ProcessValue_2 for Float64Round {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_580_VALUE }
}

impl ProcessValue for Float64SameValue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_620_VALUE }
}

impl ProcessValue_2 for Float64SameValue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_712_VALUE }
}

impl ProcessValue for Float64SpeculateSafeAdd {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_362_VALUE }
}

impl ProcessValue_2 for Float64SpeculateSafeAdd {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_741_VALUE }
}

impl ProcessValue for Float64Sqrt {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_658_VALUE }
}

impl ProcessValue_2 for Float64Sqrt {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_227_VALUE }
}

impl ProcessValue for Float64Subtract {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_766_VALUE }
}

impl ProcessValue_2 for Float64Subtract {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_211_VALUE }
}

impl ProcessValue for Float64ToBoolean {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_519_VALUE }
}

impl ProcessValue_2 for Float64ToBoolean {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_612_VALUE }
}

impl ProcessValue for Float64ToSilencedFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_752_VALUE }
}

impl ProcessValue_2 for Float64ToSilencedFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_490_VALUE }
}

impl ProcessValue for Float64ToString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_176_VALUE }
}

impl ProcessValue_2 for Float64ToString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_711_VALUE }
}

impl ProcessValue for Float64ToTagged {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_873_VALUE }
}

impl ProcessValue_2 for Float64ToTagged {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_634_VALUE }
}

impl ProcessValue for Float64ToUint8Clamped {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_339_VALUE }
}

impl ProcessValue_2 for Float64ToUint8Clamped {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_418_VALUE }
}

impl ProcessValue for ForInNext {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_689_VALUE }
}

impl ProcessValue_2 for ForInNext {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_560_VALUE }
}

impl ProcessValue for ForInPrepare {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_216_VALUE }
}

impl ProcessValue_2 for ForInPrepare {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_829_VALUE }
}

impl ProcessValue_3 for FulfillPromise {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_406_VALUE }
}

impl ProcessValue_3 for FunctionEntryStackCheck {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_65_VALUE }
}

impl ProcessValue_3 for GapMove {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_206_VALUE }
}

impl ProcessValue for GeneratorRestoreRegister {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_313_VALUE }
}

impl ProcessValue_2 for GeneratorRestoreRegister {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_185_VALUE }
}

impl ProcessValue_3 for GeneratorStore {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_281_VALUE }
}

impl ProcessValue for GenericAdd {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_818_VALUE }
}

impl ProcessValue_2 for GenericAdd {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_691_VALUE }
}

impl ProcessValue for GenericBitwiseAnd {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_162_VALUE }
}

impl ProcessValue_2 for GenericBitwiseAnd {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_660_VALUE }
}

impl ProcessValue for GenericBitwiseNot {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_123_VALUE }
}

impl ProcessValue_2 for GenericBitwiseNot {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_860_VALUE }
}

impl ProcessValue for GenericBitwiseOr {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_670_VALUE }
}

impl ProcessValue_2 for GenericBitwiseOr {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_735_VALUE }
}

impl ProcessValue for GenericBitwiseXor {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_31_VALUE }
}

impl ProcessValue_2 for GenericBitwiseXor {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_700_VALUE }
}

impl ProcessValue for GenericDecrement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_601_VALUE }
}

impl ProcessValue_2 for GenericDecrement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_796_VALUE }
}

impl ProcessValue for GenericDivide {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_737_VALUE }
}

impl ProcessValue_2 for GenericDivide {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_367_VALUE }
}

impl ProcessValue for GenericEqual {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_653_VALUE }
}

impl ProcessValue_2 for GenericEqual {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_500_VALUE }
}

impl ProcessValue for GenericExponentiate {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_661_VALUE }
}

impl ProcessValue_2 for GenericExponentiate {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_756_VALUE }
}

impl ProcessValue for GenericGreaterThanOrEqual {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_584_VALUE }
}

impl ProcessValue_2 for GenericGreaterThanOrEqual {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_552_VALUE }
}

impl ProcessValue for GenericGreaterThan {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_34_VALUE }
}

impl ProcessValue_2 for GenericGreaterThan {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_393_VALUE }
}

impl ProcessValue for GenericIncrement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_769_VALUE }
}

impl ProcessValue_2 for GenericIncrement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_305_VALUE }
}

impl ProcessValue for GenericLessThanOrEqual {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_787_VALUE }
}

impl ProcessValue_2 for GenericLessThanOrEqual {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_165_VALUE }
}

impl ProcessValue for GenericLessThan {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_113_VALUE }
}

impl ProcessValue_2 for GenericLessThan {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_765_VALUE }
}

impl ProcessValue for GenericModulus {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_872_VALUE }
}

impl ProcessValue_2 for GenericModulus {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_167_VALUE }
}

impl ProcessValue for GenericMultiply {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_849_VALUE }
}

impl ProcessValue_2 for GenericMultiply {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_290_VALUE }
}

impl ProcessValue for GenericNegate {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_586_VALUE }
}

impl ProcessValue_2 for GenericNegate {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_398_VALUE }
}

impl ProcessValue for GenericShiftLeft {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_121_VALUE }
}

impl ProcessValue_2 for GenericShiftLeft {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_554_VALUE }
}

impl ProcessValue for GenericShiftRightLogical {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_861_VALUE }
}

impl ProcessValue_2 for GenericShiftRightLogical {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_680_VALUE }
}

impl ProcessValue for GenericShiftRight {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_507_VALUE }
}

impl ProcessValue_2 for GenericShiftRight {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_856_VALUE }
}

impl ProcessValue for GenericStrictEqual {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_369_VALUE }
}

impl ProcessValue_2 for GenericStrictEqual {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_221_VALUE }
}

impl ProcessValue for GenericSubtract {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_273_VALUE }
}

impl ProcessValue_2 for GenericSubtract {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_210_VALUE }
}

impl ProcessValue for GetContinuationPreservedEmbedderData {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_343_VALUE }
}

impl ProcessValue_2 for GetContinuationPreservedEmbedderData {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_458_VALUE }
}

impl ProcessValue for GetIterator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_3_VALUE }
}

impl ProcessValue_2 for GetIterator {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_447_VALUE }
}

impl ProcessValue for GetKeyedGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_557_VALUE }
}

impl ProcessValue_2 for GetKeyedGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_50_VALUE }
}

impl ProcessValue for GetSecondReturnedValue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_594_VALUE }
}

impl ProcessValue_2 for GetSecondReturnedValue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_78_VALUE }
}

impl ProcessValue for GetTemplateObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_599_VALUE }
}

impl ProcessValue_2 for GetTemplateObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_344_VALUE }
}

impl ProcessValue_3 for HandleNoHeapWritesInterrupt {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_299_VALUE }
}

impl ProcessValue for HasInPrototypeChain {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_738_VALUE }
}

impl ProcessValue_2 for HasInPrototypeChain {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_473_VALUE }
}

impl ProcessValue for HeapConstant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_333_VALUE }
}

impl ProcessValue_2 for HeapConstant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_445_VALUE }
}

impl ProcessValue for HoleyFloat64Constant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_5_VALUE }
}

impl ProcessValue_2 for HoleyFloat64Constant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_800_VALUE }
}

impl ProcessValue for HoleyFloat64IsUndefinedOrHole {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_819_VALUE }
}

impl ProcessValue_2 for HoleyFloat64IsUndefinedOrHole {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_205_VALUE }
}

impl ProcessValue for HoleyFloat64ToTagged {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_665_VALUE }
}

impl ProcessValue_2 for HoleyFloat64ToTagged {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_239_VALUE }
}

impl ProcessValue for Identity {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_727_VALUE }
}

impl ProcessValue_2 for Identity {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_45_VALUE }
}

impl ProcessValue for InitialValue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_492_VALUE }
}

impl ProcessValue_2 for InitialValue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_224_VALUE }
}

impl ProcessValue for InlinedAllocation {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_450_VALUE }
}

impl ProcessValue_2 for InlinedAllocation {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_461_VALUE }
}

impl ProcessValue for Int32AbsWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_396_VALUE }
}

impl ProcessValue_2 for Int32AbsWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_122_VALUE }
}

impl ProcessValue for Int32AddWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_145_VALUE }
}

impl ProcessValue_2 for Int32AddWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_304_VALUE }
}

impl ProcessValue for Int32Add {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_774_VALUE }
}

impl ProcessValue_2 for Int32Add {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_VALUE }
}

impl ProcessValue for Int32BitwiseAnd {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_652_VALUE }
}

impl ProcessValue_2 for Int32BitwiseAnd {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_214_VALUE }
}

impl ProcessValue for Int32BitwiseNot {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_116_VALUE }
}

impl ProcessValue_2 for Int32BitwiseNot {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_602_VALUE }
}

impl ProcessValue for Int32BitwiseOr {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_376_VALUE }
}

impl ProcessValue_2 for Int32BitwiseOr {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_199_VALUE }
}

impl ProcessValue for Int32BitwiseXor {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_577_VALUE }
}

impl ProcessValue_2 for Int32BitwiseXor {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_285_VALUE }
}

impl ProcessValue for Int32Compare {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_6_VALUE }
}

impl ProcessValue_2 for Int32Compare {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_696_VALUE }
}

impl ProcessValue for Int32Constant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_320_VALUE }
}

impl ProcessValue_2 for Int32Constant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_682_VALUE }
}

impl ProcessValue for Int32CountLeadingZeros {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_593_VALUE }
}

impl ProcessValue_2 for Int32CountLeadingZeros {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_266_VALUE }
}

impl ProcessValue for Int32DecrementWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_706_VALUE }
}

impl ProcessValue_2 for Int32DecrementWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_383_VALUE }
}

impl ProcessValue for Int32Decrement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_175_VALUE }
}

impl ProcessValue_2 for Int32Decrement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_646_VALUE }
}

impl ProcessValue for Int32DivideWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_831_VALUE }
}

impl ProcessValue_2 for Int32DivideWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_242_VALUE }
}

impl ProcessValue for Int32Divide {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_625_VALUE }
}

impl ProcessValue_2 for Int32Divide {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_120_VALUE }
}

impl ProcessValue for Int32IncrementWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_866_VALUE }
}

impl ProcessValue_2 for Int32IncrementWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_341_VALUE }
}

impl ProcessValue for Int32Increment {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_742_VALUE }
}

impl ProcessValue_2 for Int32Increment {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_494_VALUE }
}

impl ProcessValue for Int32ModulusWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_80_VALUE }
}

impl ProcessValue_2 for Int32ModulusWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_194_VALUE }
}

impl ProcessValue for Int32MultiplyOverflownBits {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_389_VALUE }
}

impl ProcessValue_2 for Int32MultiplyOverflownBits {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_867_VALUE }
}

impl ProcessValue for Int32MultiplyWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_90_VALUE }
}

impl ProcessValue_2 for Int32MultiplyWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_385_VALUE }
}

impl ProcessValue for Int32Multiply {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_543_VALUE }
}

impl ProcessValue_2 for Int32Multiply {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_401_VALUE }
}

impl ProcessValue for Int32NegateWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_836_VALUE }
}

impl ProcessValue_2 for Int32NegateWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_427_VALUE }
}

impl ProcessValue for Int32ShiftLeft {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_258_VALUE }
}

impl ProcessValue_2 for Int32ShiftLeft {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_411_VALUE }
}

impl ProcessValue for Int32ShiftRightLogical {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_656_VALUE }
}

impl ProcessValue_2 for Int32ShiftRightLogical {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_111_VALUE }
}

impl ProcessValue for Int32ShiftRight {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_134_VALUE }
}

impl ProcessValue_2 for Int32ShiftRight {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_730_VALUE }
}

impl ProcessValue for Int32SubtractWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_356_VALUE }
}

impl ProcessValue_2 for Int32SubtractWithOverflow {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_54_VALUE }
}

impl ProcessValue for Int32Subtract {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_204_VALUE }
}

impl ProcessValue_2 for Int32Subtract {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_555_VALUE }
}

impl ProcessValue for Int32ToBoolean {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_528_VALUE }
}

impl ProcessValue_2 for Int32ToBoolean {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_419_VALUE }
}

impl ProcessValue for Int32ToNumber {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_497_VALUE }
}

impl ProcessValue_2 for Int32ToNumber {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_864_VALUE }
}

impl ProcessValue for Int32ToString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_514_VALUE }
}

impl ProcessValue_2 for Int32ToString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_52_VALUE }
}

impl ProcessValue for Int32ToUint8Clamped {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_169_VALUE }
}

impl ProcessValue_2 for Int32ToUint8Clamped {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_336_VALUE }
}

impl ProcessValue for IntPtrConstant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_161_VALUE }
}

impl ProcessValue_2 for IntPtrConstant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_618_VALUE }
}

impl ProcessValue for IntPtrToBoolean {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_733_VALUE }
}

impl ProcessValue_2 for IntPtrToBoolean {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_96_VALUE }
}

impl ProcessValue for IntPtrToNumber {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_301_VALUE }
}

impl ProcessValue_2 for IntPtrToNumber {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_23_VALUE }
}

impl ProcessValue_5 for JumpLoop {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_128_VALUE }
}

impl ProcessValue_5 for Jump {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_102_VALUE }
}

impl ProcessValue for LoadContextSlotNoCells {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_846_VALUE }
}

impl ProcessValue_2 for LoadContextSlotNoCells {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_615_VALUE }
}

impl ProcessValue for LoadContextSlot {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_57_VALUE }
}

impl ProcessValue_2 for LoadContextSlot {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_422_VALUE }
}

impl ProcessValue for LoadDataViewByteLength {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_647_VALUE }
}

impl ProcessValue_2 for LoadDataViewByteLength {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_228_VALUE }
}

impl ProcessValue for LoadDataViewDataPointer {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_505_VALUE }
}

impl ProcessValue_2 for LoadDataViewDataPointer {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_372_VALUE }
}

impl ProcessValue for LoadDictionaryField {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_537_VALUE }
}

impl ProcessValue_2 for LoadDictionaryField {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_187_VALUE }
}

impl ProcessValue for LoadDoubleConstantTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_280_VALUE }
}

impl ProcessValue_2 for LoadDoubleConstantTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_810_VALUE }
}

impl ProcessValue for LoadDoubleDataViewElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_764_VALUE }
}

impl ProcessValue_2 for LoadDoubleDataViewElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_386_VALUE }
}

impl ProcessValue for LoadDoubleTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_196_VALUE }
}

impl ProcessValue_2 for LoadDoubleTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_298_VALUE }
}

impl ProcessValue for LoadEnumCacheLength {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_219_VALUE }
}

impl ProcessValue_2 for LoadEnumCacheLength {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_489_VALUE }
}

impl ProcessValue for LoadFixedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_24_VALUE }
}

impl ProcessValue_2 for LoadFixedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_816_VALUE }
}

impl ProcessValue for LoadFixedDoubleArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_585_VALUE }
}

impl ProcessValue_2 for LoadFixedDoubleArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_520_VALUE }
}

impl ProcessValue for LoadFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_195_VALUE }
}

impl ProcessValue_2 for LoadFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_309_VALUE }
}

impl ProcessValue for LoadGlobal {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_563_VALUE }
}

impl ProcessValue_2 for LoadGlobal {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_56_VALUE }
}

impl ProcessValue for LoadHoleyFixedDoubleArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_279_VALUE }
}

impl ProcessValue_2 for LoadHoleyFixedDoubleArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_425_VALUE }
}

impl ProcessValue for LoadInt32DataViewElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_732_VALUE }
}

impl ProcessValue_2 for LoadInt32DataViewElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_705_VALUE }
}

impl ProcessValue for LoadInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_355_VALUE }
}

impl ProcessValue_2 for LoadInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_854_VALUE }
}

impl ProcessValue for LoadNamedFromSuperGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_827_VALUE }
}

impl ProcessValue_2 for LoadNamedFromSuperGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_87_VALUE }
}

impl ProcessValue for LoadNamedGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_243_VALUE }
}

impl ProcessValue_2 for LoadNamedGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_830_VALUE }
}

impl ProcessValue for LoadSignedIntConstantTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_58_VALUE }
}

impl ProcessValue_2 for LoadSignedIntConstantTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_484_VALUE }
}

impl ProcessValue for LoadSignedIntTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_370_VALUE }
}

impl ProcessValue_2 for LoadSignedIntTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_59_VALUE }
}

impl ProcessValue for LoadTaggedFieldByFieldIndex {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_468_VALUE }
}

impl ProcessValue_2 for LoadTaggedFieldByFieldIndex {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_821_VALUE }
}

impl ProcessValue for LoadTaggedField {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_310_VALUE }
}

impl ProcessValue_2 for LoadTaggedField {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_332_VALUE }
}

impl ProcessValue for LoadTypedArrayLength {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_595_VALUE }
}

impl ProcessValue_2 for LoadTypedArrayLength {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_269_VALUE }
}

impl ProcessValue for LoadUint32DataViewElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_371_VALUE }
}

impl ProcessValue_2 for LoadUint32DataViewElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_650_VALUE }
}

impl ProcessValue for LoadUnsignedIntConstantTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_568_VALUE }
}

impl ProcessValue_2 for LoadUnsignedIntConstantTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_382_VALUE }
}

impl ProcessValue for LoadUnsignedIntTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_366_VALUE }
}

impl ProcessValue_2 for LoadUnsignedIntTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_303_VALUE }
}

impl ProcessValue for LogicalNot {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_373_VALUE }
}

impl ProcessValue_2 for LogicalNot {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_251_VALUE }
}

impl ProcessValue_3 for MajorGCForCompilerTesting {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_158_VALUE }
}

impl ProcessValue for MapPrototypeGetInt32Key {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_708_VALUE }
}

impl ProcessValue_2 for MapPrototypeGetInt32Key {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_66_VALUE }
}

impl ProcessValue for MapPrototypeGet {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_183_VALUE }
}

impl ProcessValue_2 for MapPrototypeGet {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_18_VALUE }
}

impl ProcessValue for MaybeGrowFastElements {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_286_VALUE }
}

impl ProcessValue_2 for MaybeGrowFastElements {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_799_VALUE }
}

impl ProcessValue for MigrateMapIfNeeded {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_151_VALUE }
}

impl ProcessValue_2 for MigrateMapIfNeeded {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_314_VALUE }
}

impl ProcessValue for NewConsString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_76_VALUE }
}

impl ProcessValue_2 for NewConsString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_629_VALUE }
}

impl ProcessValue for NumberToString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_575_VALUE }
}

impl ProcessValue_2 for NumberToString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_725_VALUE }
}

impl ProcessValue for ObjectIsArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_247_VALUE }
}

impl ProcessValue_2 for ObjectIsArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_736_VALUE }
}

impl ProcessValue for ProcessWasmArgument {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_160_VALUE }
}

impl ProcessValue_2 for ProcessWasmArgument {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_267_VALUE }
}

impl ProcessValue_3 for ReduceInterruptBudgetForLoop {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_544_VALUE }
}

impl ProcessValue_3 for ReduceInterruptBudgetForReturn {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_10_VALUE }
}

impl ProcessValue for RegisterInput {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_758_VALUE }
}

impl ProcessValue_2 for RegisterInput {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_213_VALUE }
}

impl ProcessValue for RestLength {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_147_VALUE }
}

impl ProcessValue_2 for RestLength {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_759_VALUE }
}

impl ProcessValue_3 for Retain {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_408_VALUE }
}

impl ProcessValue_3 for Return {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_163_VALUE }
}

impl ProcessValue for ReturnedValue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_225_VALUE }
}

impl ProcessValue_2 for ReturnedValue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_114_VALUE }
}

impl ProcessValue for RootConstant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_645_VALUE }
}

impl ProcessValue_2 for RootConstant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_430_VALUE }
}

impl ProcessValue_3 for SetContinuationPreservedEmbedderData {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_698_VALUE }
}

impl ProcessValue for SetKeyedGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_781_VALUE }
}

impl ProcessValue_2 for SetKeyedGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_481_VALUE }
}

impl ProcessValue for SetNamedGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_674_VALUE }
}

impl ProcessValue_2 for SetNamedGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_302_VALUE }
}

impl ProcessValue for SetPendingMessage {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_621_VALUE }
}

impl ProcessValue_2 for SetPendingMessage {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_349_VALUE }
}

impl ProcessValue for SetPrototypeHas {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_33_VALUE }
}

impl ProcessValue_2 for SetPrototypeHas {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_590_VALUE }
}

impl ProcessValue for SmiConstant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_287_VALUE }
}

impl ProcessValue_2 for SmiConstant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_852_VALUE }
}

impl ProcessValue for SmiToString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_271_VALUE }
}

impl ProcessValue_2 for SmiToString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_440_VALUE }
}

impl ProcessValue_3 for StoreContextSlotWithWriteBarrier {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_118_VALUE }
}

impl ProcessValue_3 for StoreDoubleConstantTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_312_VALUE }
}

impl ProcessValue_3 for StoreDoubleDataViewElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_703_VALUE }
}

impl ProcessValue_3 for StoreDoubleTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_553_VALUE }
}

impl ProcessValue_3 for StoreFixedArrayElementNoWriteBarrier {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_442_VALUE }
}

impl ProcessValue_3 for StoreFixedArrayElementWithWriteBarrier {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_130_VALUE }
}

impl ProcessValue_6 for StoreFixedDoubleArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_729_VALUE }
}

impl ProcessValue_3 for StoreFixedDoubleArrayHole {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_697_VALUE }
}

impl ProcessValue_6 for StoreFixedHoleyDoubleArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_189_VALUE }
}

impl ProcessValue_3 for StoreFloat64ContextCell {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_46_VALUE }
}

impl ProcessValue_3 for StoreFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_701_VALUE }
}

impl ProcessValue for StoreGlobal {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_679_VALUE }
}

impl ProcessValue_2 for StoreGlobal {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_424_VALUE }
}

impl ProcessValue for StoreInArrayLiteralGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_548_VALUE }
}

impl ProcessValue_2 for StoreInArrayLiteralGeneric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_813_VALUE }
}

impl ProcessValue_3 for StoreInt32ContextCell {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_485_VALUE }
}

impl ProcessValue_3 for StoreInt32DataViewElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_773_VALUE }
}

impl ProcessValue_3 for StoreInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_171_VALUE }
}

impl ProcessValue_3 for StoreIntConstantTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_200_VALUE }
}

impl ProcessValue_3 for StoreIntTypedArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_597_VALUE }
}

impl ProcessValue_3 for StoreMap {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_360_VALUE }
}

impl ProcessValue_3 for StoreSmiContextCell {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_403_VALUE }
}

impl ProcessValue_3 for StoreTaggedFieldNoWriteBarrier {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_632_VALUE }
}

impl ProcessValue_3 for StoreTaggedFieldWithWriteBarrier {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_71_VALUE }
}

impl ProcessValue_3 for StoreTrustedPointerFieldWithWriteBarrier {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_687_VALUE }
}

impl ProcessValue for StringAt {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_328_VALUE }
}

impl ProcessValue_2 for StringAt {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_351_VALUE }
}

impl ProcessValue for StringConcat {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_429_VALUE }
}

impl ProcessValue_2 for StringConcat {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_359_VALUE }
}

impl ProcessValue for StringEqual {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_88_VALUE }
}

impl ProcessValue_2 for StringEqual {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_753_VALUE }
}

impl ProcessValue for StringIndexOf {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_294_VALUE }
}

impl ProcessValue_2 for StringIndexOf {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_535_VALUE }
}

impl ProcessValue for StringLength {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_527_VALUE }
}

impl ProcessValue_2 for StringLength {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_551_VALUE }
}

impl ProcessValue for StringLocaleCompareIntl {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_43_VALUE }
}

impl ProcessValue_2 for StringLocaleCompareIntl {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_44_VALUE }
}

impl ProcessValue for StringSlice {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_106_VALUE }
}

impl ProcessValue_2 for StringSlice {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_539_VALUE }
}

impl ProcessValue for StringSubstring {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_850_VALUE }
}

impl ProcessValue_2 for StringSubstring {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_136_VALUE }
}

impl ProcessValue_4 for Switch {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_540_VALUE }
}

impl ProcessValue for TaggedCountLeadingZeros {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_802_VALUE }
}

impl ProcessValue_2 for TaggedCountLeadingZeros {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_245_VALUE }
}

impl ProcessValue for TaggedEqual {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_496_VALUE }
}

impl ProcessValue_2 for TaggedEqual {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_525_VALUE }
}

impl ProcessValue for TaggedIndexConstant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_417_VALUE }
}

impl ProcessValue_2 for TaggedIndexConstant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_218_VALUE }
}

impl ProcessValue for TaggedNotEqual {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_663_VALUE }
}

impl ProcessValue_2 for TaggedNotEqual {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_688_VALUE }
}

impl ProcessValue for TestInstanceOf {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_229_VALUE }
}

impl ProcessValue_2 for TestInstanceOf {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_353_VALUE }
}

impl ProcessValue for TestTypeOf {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_559_VALUE }
}

impl ProcessValue_2 for TestTypeOf {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_256_VALUE }
}

impl ProcessValue for TestUndetectable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_637_VALUE }
}

impl ProcessValue_2 for TestUndetectable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_762_VALUE }
}

impl ProcessValue_3 for ThrowIfNotCallable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_348_VALUE }
}

impl ProcessValue_3 for ThrowIfNotSuperConstructor {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_105_VALUE }
}

impl ProcessValue_3 for ThrowReferenceErrorIfTdzHole {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_623_VALUE }
}

impl ProcessValue_3 for ThrowSuperAlreadyCalledIfNotTdzHole {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_583_VALUE }
}

impl ProcessValue_3 for ThrowSuperNotCalledIfTdzHole {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_400_VALUE }
}

impl ProcessValue_3 for Throw {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_202_VALUE }
}

impl ProcessValue for ToBooleanLogicalNot {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_274_VALUE }
}

impl ProcessValue_2 for ToBooleanLogicalNot {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_244_VALUE }
}

impl ProcessValue for ToBoolean {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_327_VALUE }
}

impl ProcessValue_2 for ToBoolean {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_746_VALUE }
}

impl ProcessValue for ToName {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_426_VALUE }
}

impl ProcessValue_2 for ToName {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_743_VALUE }
}

impl ProcessValue for ToNumberOrNumeric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_677_VALUE }
}

impl ProcessValue_2 for ToNumberOrNumeric {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_412_VALUE }
}

impl ProcessValue for ToObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_865_VALUE }
}

impl ProcessValue_2 for ToObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_686_VALUE }
}

impl ProcessValue for ToString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_387_VALUE }
}

impl ProcessValue_2 for ToString {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_142_VALUE }
}

impl ProcessValue_3 for TransitionAndStoreArrayElement {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_414_VALUE }
}

impl ProcessValue_3 for TransitionElementsKindOrCheckMap {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_357_VALUE }
}

impl ProcessValue for TransitionElementsKind {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_378_VALUE }
}

impl ProcessValue_2 for TransitionElementsKind {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_498_VALUE }
}

impl ProcessValue_3 for Trap {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_847_VALUE }
}

impl ProcessValue for TruncateCheckedNumberAsSafeIntToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_215_VALUE }
}

impl ProcessValue_2 for TruncateCheckedNumberAsSafeIntToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_627_VALUE }
}

impl ProcessValue for TruncateCheckedNumberOrOddballToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_617_VALUE }
}

impl ProcessValue_2 for TruncateCheckedNumberOrOddballToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_685_VALUE }
}

impl ProcessValue for TruncateFloat64AsSafeIntToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_217_VALUE }
}

impl ProcessValue_2 for TruncateFloat64AsSafeIntToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_237_VALUE }
}

impl ProcessValue for TruncateFloat64ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_487_VALUE }
}

impl ProcessValue_2 for TruncateFloat64ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_669_VALUE }
}

impl ProcessValue for TruncateHoleyFloat64AsSafeIntToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_841_VALUE }
}

impl ProcessValue_2 for TruncateHoleyFloat64AsSafeIntToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_276_VALUE }
}

impl ProcessValue for TruncateHoleyFloat64ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_2_VALUE }
}

impl ProcessValue_2 for TruncateHoleyFloat64ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_851_VALUE }
}

impl ProcessValue for TruncateUint32ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_131_VALUE }
}

impl ProcessValue_2 for TruncateUint32ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_508_VALUE }
}

impl ProcessValue for TruncateUnsafeNumberAsSafeIntToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_776_VALUE }
}

impl ProcessValue_2 for TruncateUnsafeNumberAsSafeIntToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_277_VALUE }
}

impl ProcessValue for TruncateUnsafeNumberOrOddballToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_462_VALUE }
}

impl ProcessValue_2 for TruncateUnsafeNumberOrOddballToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_186_VALUE }
}

impl ProcessValue for TrustedConstant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_571_VALUE }
}

impl ProcessValue_2 for TrustedConstant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_125_VALUE }
}

impl ProcessValue_3 for TurbofanStaticAssert {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_710_VALUE }
}

impl ProcessValue for Uint32Constant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_330_VALUE }
}

impl ProcessValue_2 for Uint32Constant {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_745_VALUE }
}

impl ProcessValue for Uint32ToNumber {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_119_VALUE }
}

impl ProcessValue_2 for Uint32ToNumber {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_785_VALUE }
}

impl ProcessValue for Uint32ToUint8Clamped {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_308_VALUE }
}

impl ProcessValue_2 for Uint32ToUint8Clamped {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_844_VALUE }
}

impl ProcessValue for UnsafeFloat64ToHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_233_VALUE }
}

impl ProcessValue_2 for UnsafeFloat64ToHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_104_VALUE }
}

impl ProcessValue for UnsafeFloat64ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_676_VALUE }
}

impl ProcessValue_2 for UnsafeFloat64ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_798_VALUE }
}

impl ProcessValue for UnsafeHoleyFloat64ToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_784_VALUE }
}

impl ProcessValue_2 for UnsafeHoleyFloat64ToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_380_VALUE }
}

impl ProcessValue for UnsafeHoleyFloat64ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_853_VALUE }
}

impl ProcessValue_2 for UnsafeHoleyFloat64ToInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_683_VALUE }
}

impl ProcessValue for UnsafeInt32ToUint32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_150_VALUE }
}

impl ProcessValue_2 for UnsafeInt32ToUint32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_124_VALUE }
}

impl ProcessValue for UnsafeNumberOrOddballToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_782_VALUE }
}

impl ProcessValue_2 for UnsafeNumberOrOddballToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_768_VALUE }
}

impl ProcessValue for UnsafeNumberOrOddballToHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_624_VALUE }
}

impl ProcessValue_2 for UnsafeNumberOrOddballToHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_493_VALUE }
}

impl ProcessValue for UnsafeNumberToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_566_VALUE }
}

impl ProcessValue_2 for UnsafeNumberToFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_61_VALUE }
}

impl ProcessValue for UnsafeSmiTagFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_572_VALUE }
}

impl ProcessValue_2 for UnsafeSmiTagFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_480_VALUE }
}

impl ProcessValue for UnsafeSmiTagHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_662_VALUE }
}

impl ProcessValue_2 for UnsafeSmiTagHoleyFloat64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_806_VALUE }
}

impl ProcessValue for UnsafeSmiTagInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_431_VALUE }
}

impl ProcessValue_2 for UnsafeSmiTagInt32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_240_VALUE }
}

impl ProcessValue for UnsafeSmiTagIntPtr {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_25_VALUE }
}

impl ProcessValue_2 for UnsafeSmiTagIntPtr {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_564_VALUE }
}

impl ProcessValue for UnsafeSmiTagUint32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_805_VALUE }
}

impl ProcessValue_2 for UnsafeSmiTagUint32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_793_VALUE }
}

impl ProcessValue for UnsafeSmiUntag {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_263_VALUE }
}

impl ProcessValue_2 for UnsafeSmiUntag {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_482_VALUE }
}

impl ProcessValue for UnwrapStringWrapper {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_22_VALUE }
}

impl ProcessValue_2 for UnwrapStringWrapper {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_550_VALUE }
}

impl ProcessValue for UpdateJSArrayLength {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_89_VALUE }
}

impl ProcessValue_2 for UpdateJSArrayLength {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_684_VALUE }
}

impl ProcessValue for VirtualObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_486_VALUE }
}

impl ProcessValue_2 for VirtualObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_817_VALUE }
}

impl ProcessValue for WeakMapPrototypeGet {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_511_VALUE }
}

impl ProcessValue_2 for WeakMapPrototypeGet {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_763_VALUE }
}

impl ContinueEmitMoveChainValue_3<false> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_143_VALUE }
}

impl ContinueEmitMoveChainValue_2<false> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_513_VALUE }
}

impl ContinueEmitMoveChainValue<false, i32, Register> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_709_VALUE }
}

impl ContinueEmitMoveChainValue<false, Register, i32> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_193_VALUE }
}

impl ContinueEmitMoveChainValue_4<false> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_13_VALUE }
}

impl ContinueEmitMoveChainValue_5<false> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_315_VALUE }
}

impl ContinueEmitMoveChainValue_3<true> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_250_VALUE }
}

impl ContinueEmitMoveChainValue_2<true> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_415_VALUE }
}

impl ContinueEmitMoveChainValue<true, i32, Register> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_778_VALUE }
}

impl ContinueEmitMoveChainValue<true, Register, i32> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_815_VALUE }
}

impl ContinueEmitMoveChainValue_4<true> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_619_VALUE }
}

impl ContinueEmitMoveChainValue_5<true> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_761_VALUE }
}

impl ContinueEmitMoveChainValue_3<false> for XMMRegister {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_488_VALUE }
}

impl ContinueEmitMoveChainValue_2<false> for XMMRegister {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_166_VALUE }
}

impl ContinueEmitMoveChainValue<false, i32, XMMRegister> for XMMRegister {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_180_VALUE }
}

impl ContinueEmitMoveChainValue<false, XMMRegister, i32> for XMMRegister {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_181_VALUE }
}

impl StartEmitMoveChainValue<false, i32> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_20_VALUE }
}

impl StartEmitMoveChainValue_2<false, i32> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_681_VALUE }
}

impl StartEmitMoveChainValue<false, Register> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_141_VALUE }
}

impl StartEmitMoveChainValue_2<false, Register> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_643_VALUE }
}

impl StartEmitMoveChainValue<true, i32> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_159_VALUE }
}

impl StartEmitMoveChainValue_2<true, i32> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_63_VALUE }
}

impl StartEmitMoveChainValue<true, Register> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_707_VALUE }
}

impl StartEmitMoveChainValue_2<true, Register> for Register {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_750_VALUE }
}

impl StartEmitMoveChainValue<false, i32> for XMMRegister {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_648_VALUE }
}

impl StartEmitMoveChainValue_2<false, i32> for XMMRegister {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_439_VALUE }
}

impl StartEmitMoveChainValue<false, XMMRegister> for XMMRegister {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_435_VALUE }
}

impl StartEmitMoveChainValue_2<false, XMMRegister> for XMMRegister {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> { &SOURCE_LOCATION_IMPL_384_VALUE }
}

#[cfg(feature = "cctest")]
impl TestDictionaryAllocationValue for NameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_63_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestDictionaryAllocationValue for OrderedHashMap {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_157_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestDictionaryAllocationValue for OrderedHashSet {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_56_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestDictionaryAllocationValue for OrderedNameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_162_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestEntryToIndexValue for GlobalDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_36_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestEntryToIndexValue for NameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_43_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestNameDictionaryLookupValue_5 for GlobalDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_8_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestNameDictionaryLookupValue_6 for GlobalDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_82_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestNameDictionaryLookupValue_2 for GlobalDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_52_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestNameDictionaryLookupValue_4 for GlobalDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_46_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestNameDictionaryLookupValue for GlobalDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_28_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestNameDictionaryLookupValue_3 for GlobalDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_164_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestNameDictionaryLookupValue_5 for NameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_91_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestNameDictionaryLookupValue_6 for NameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_163_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestNameDictionaryLookupValue_2 for NameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_87_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestNameDictionaryLookupValue_4 for NameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_38_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestNameDictionaryLookupValue for NameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_150_VALUE
    }
}

#[cfg(feature = "cctest")]
impl TestNameDictionaryLookupValue_3 for NameDictionary {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::cctest::copies::lib::source_location::SOURCE_LOCATION_IMPL_74_VALUE
    }
}

#[cfg(feature = "unittests")]
impl InterGenerationalPointerTestValue<SimpleGCedVtable<131072>> for SimpleGCedVtable<131072> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_47_VALUE
    }
}

#[cfg(feature = "unittests")]
impl InterGenerationalPointerTestValue<SimpleGCedVtable<64>> for SimpleGCedVtable<131072> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_9_VALUE
    }
}

#[cfg(feature = "unittests")]
impl InterGenerationalPointerTestValue<SimpleGCedVtable<131072>> for SimpleGCedVtable<64> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_38_VALUE
    }
}

#[cfg(feature = "unittests")]
impl InterGenerationalPointerTestValue<SimpleGCedVtable<64>> for SimpleGCedVtable<64> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_286_VALUE
    }
}

#[cfg(feature = "unittests")]
impl TestRememberedSetInvalidationValue<SimpleGCedVtable<131072>> for SimpleGCedVtable<131072> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_308_VALUE
    }
}

#[cfg(feature = "unittests")]
impl TestRememberedSetInvalidationValue<SimpleGCedVtable<64>> for SimpleGCedVtable<131072> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_458_VALUE
    }
}

#[cfg(feature = "unittests")]
impl TestRememberedSetInvalidationValue<SimpleGCedVtable<131072>> for SimpleGCedVtable<64> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_491_VALUE
    }
}

#[cfg(feature = "unittests")]
impl TestRememberedSetInvalidationValue<SimpleGCedVtable<64>> for SimpleGCedVtable<64> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_183_VALUE
    }
}

#[cfg(feature = "unittests")]
impl CallOnForegroundThreadValue for DefaultPlatform {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_595_VALUE
    }
}

#[cfg(feature = "unittests")]
impl CallOnForegroundThreadValue for DefaultPlatformWithMockTime {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_285_VALUE
    }
}

#[cfg(feature = "unittests")]
impl ConstructAtValue<*mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>
    for BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_541_VALUE
    }
}

#[cfg(feature = "unittests")]
impl
    ConstructAtValue_2<
        *const BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
        *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    > for BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_142_VALUE
    }
}

#[cfg(feature = "unittests")]
impl ConstructAtValue<*mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>>
    for BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_307_VALUE
    }
}

#[cfg(feature = "unittests")]
impl
    ConstructAtValue_2<
        *const BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
        *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    > for BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_431_VALUE
    }
}

#[cfg(feature = "unittests")]
impl ConstructAtValue<*mut BasicPersistent<GCed, StrongPersistentPolicy>>
    for BasicPersistent<GCed, StrongPersistentPolicy>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_81_VALUE
    }
}

#[cfg(feature = "unittests")]
impl
    ConstructAtValue_2<
        *const BasicPersistent<GCed, StrongPersistentPolicy>,
        *mut BasicPersistent<GCed, StrongPersistentPolicy>,
    > for BasicPersistent<GCed, StrongPersistentPolicy>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_581_VALUE
    }
}

#[cfg(feature = "unittests")]
impl ConstructAtValue<*mut BasicPersistent<GCed, WeakPersistentPolicy>>
    for BasicPersistent<GCed, WeakPersistentPolicy>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_360_VALUE
    }
}

#[cfg(feature = "unittests")]
impl
    ConstructAtValue_2<
        *const BasicPersistent<GCed, WeakPersistentPolicy>,
        *mut BasicPersistent<GCed, WeakPersistentPolicy>,
    > for BasicPersistent<GCed, WeakPersistentPolicy>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_179_VALUE
    }
}

#[cfg(feature = "unittests")]
impl ConstructAtValue<*mut BasicPersistent131072GCed> for BasicPersistent131072GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_503_VALUE
    }
}

#[cfg(feature = "unittests")]
impl ConstructAtValue<*mut BasicPersistent8> for BasicPersistent8 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_55_VALUE
    }
}

#[cfg(feature = "unittests")]
impl ConstructAtValue_2<*mut *mut EphemeronKey, *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy>>
    for BasicPersistent<EphemeronKey, StrongPersistentPolicy>
{
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<source_location_impl> {
        &crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_331_VALUE
    }
}
