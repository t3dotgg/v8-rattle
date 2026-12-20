// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/maglev-graph-processor-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_PersistentHandles;
use crate::src::copies::lib::array::{array_ValueNode_ptr_1, array_ValueNode_ptr_2};
use crate::src::copies::lib::initializer_list::{initializer_list_ValueNode_ptr, initializer_list_bool};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::handles::handles::HandleScope;
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::{MaglevCallerDetails, MaglevGraphBuilder};
use crate::src::maglev::maglev_graph_optimizer::{MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer};
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, ProcessResult, block_process_result, process_result};
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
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
    MapPrototypeGet, MapPrototypeGetInt32Key, MaybeGrowFastElements, MigrateMapIfNeeded, NewConsString, NumberToString,
    ObjectIsArray, Phi, ProcessWasmArgument, ReduceInterruptBudgetForLoop, ReduceInterruptBudgetForReturn,
    RegisterInput, RestLength, Retain, Return, ReturnedValue, RootConstant, SetContinuationPreservedEmbedderData,
    SetKeyedGeneric, SetNamedGeneric, SetPendingMessage, SetPrototypeHas, SmiConstant, SmiToString,
    StoreContextSlotWithWriteBarrier, StoreDoubleConstantTypedArrayElement, StoreDoubleDataViewElement,
    StoreDoubleTypedArrayElement, StoreFixedArrayElementNoWriteBarrier, StoreFixedArrayElementWithWriteBarrier,
    StoreFixedDoubleArrayElement, StoreFixedDoubleArrayHole, StoreFixedHoleyDoubleArrayElement, StoreFloat64,
    StoreFloat64ContextCell, StoreGlobal, StoreInArrayLiteralGeneric, StoreInt32, StoreInt32ContextCell,
    StoreInt32DataViewElement, StoreIntConstantTypedArrayElement, StoreIntTypedArrayElement, StoreMap,
    StoreSmiContextCell, StoreTaggedFieldNoWriteBarrier, StoreTaggedFieldWithWriteBarrier,
    StoreTrustedPointerFieldWithWriteBarrier, StringAt, StringConcat, StringEqual, StringIndexOf, StringLength,
    StringLocaleCompareIntl, StringSlice, StringSubstring, Switch, TaggedCountLeadingZeros, TaggedEqual,
    TaggedIndexConstant, TaggedNotEqual, TestInstanceOf, TestTypeOf, TestUndetectable, Throw, ThrowIfNotCallable,
    ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole, ThrowSuperAlreadyCalledIfNotTdzHole,
    ThrowSuperNotCalledIfTdzHole, ToBoolean, ToBooleanLogicalNot, ToName, ToNumberOrNumeric, ToObject, ToString,
    TransitionAndStoreArrayElement, TransitionElementsKind, TransitionElementsKindOrCheckMap, Trap,
    TruncateCheckedNumberAsSafeIntToInt32, TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32,
    TruncateFloat64ToInt32, TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32,
    TruncateUnsafeNumberAsSafeIntToInt32, TruncateUnsafeNumberOrOddballToInt32, TrustedConstant, TurbofanStaticAssert,
    Uint32Constant, Uint32ToNumber, Uint32ToUint8Clamped, UnsafeFloat64ToHoleyFloat64, UnsafeFloat64ToInt32,
    UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag, UnwrapStringWrapper,
    UpdateJSArrayLength, ValueNode, VirtualObject, WeakMapPrototypeGet,
};
use crate::src::maglev::maglev_kna_processor::RecomputeKnownNodeAspectsProcessor;
use crate::src::maglev::maglev_known_node_aspects::KnownNodeAspects;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::ReachableExceptionHandlerTracker;
use crate::src::maglev::maglev_range_analysis::NodeRanges;
use crate::src::maglev::maglev_reducer::{BasicBlockPosition, MaglevReducer_MaglevGraphOptimizer};
use crate::src::roots::roots::root_index;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone_containers::{internal_ZoneVector_BasicBlock_ptr_8d3f0, internal_ZoneVector_Node_ptr_61005};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2088_22088, __Cr_unique_ptr_594b_6594b, make_unique_45d5, make_unique_56c4, make_unique_643e,
    make_unique_9378, make_unique_9f6a, make_unique_ff58, unique_ptr_1c5a, unique_ptr_1ff0, unique_ptr_705c,
    unique_ptr_f570,
};
use crate::test_::unittests::copies::src::maglev::maglev_graph_processor::GraphBackwardProcessor_ad07;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_MaglevGraphProcessorTest, SuiteApiResolver_MaglevGraphProcessorTest,
};
use crate::test_::unittests::test_utils::{TestWithNativeContext, TestWithNativeContextAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest {
    pub base: TestWithNativeContextAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTest),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTest),
    pub SetUp: unsafe fn(*mut MaglevGraphProcessorTest),
    pub TearDown: unsafe fn(*mut MaglevGraphProcessorTest),
    pub TestBody: unsafe fn(*mut MaglevGraphProcessorTest),
    pub Setup: unsafe fn(*mut MaglevGraphProcessorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphProcessorTest_VTABLE: rt::Const<(rt::VTable<MaglevGraphProcessorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MaglevGraphProcessorTest_vtable {
            destroy: MaglevGraphProcessorTest::dtor,
            delete: |p0| unsafe {
                MaglevGraphProcessorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MaglevGraphProcessorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::ctor(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = &raw const MaglevGraphProcessorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContextAndZone::dtor(this as *mut TestWithNativeContextAndZone);
    }

    #[inline]
    pub unsafe fn maglev_RunSubgraphTest_Lambda_Lambda_ref_26_18aaf(
        this: *mut Self,
        body: *mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_TestBody_Lambda,
    ) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
        let script: *const i8 = c"\n      function f(a) { return a; }\n      %PrepareFunctionForOptimization(f);\n      f(1);\n      (f)\n    ".as_ptr();
        let function = TestWithNativeContext::RunJS_JSFunction(this as *mut TestWithNativeContext, script);
        let mut info = MaglevCompilationInfo::New(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        let mut persistent_scope = rt::room!(PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            &raw mut persistent_scope,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let _persistent_scope = rt::guard(&raw mut persistent_scope);
        rt::large!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevGraphBuilder::Build(graph_builder)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        43,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.Build()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut tracker = rt::room!(ReachableExceptionHandlerTracker);
        ReachableExceptionHandlerTracker::ctor(&raw mut tracker, graph);
        let _tracker = rt::guard(&raw mut tracker);
        rt::large!(kna_processor, RecomputeKnownNodeAspectsProcessor);
        RecomputeKnownNodeAspectsProcessor::ctor(kna_processor, graph, &raw mut tracker);
        let _kna_processor = rt::guard(kna_processor);
        rt::large!(optimizer, MaglevGraphOptimizer);
        MaglevGraphOptimizer::ctor(optimizer, graph, kna_processor, std::ptr::null_mut::<NodeRanges>());
        let _optimizer = rt::guard(optimizer);
        rt::large!(reducer, MaglevReducer_MaglevGraphOptimizer);
        MaglevReducer_MaglevGraphOptimizer::ctor(
            reducer,
            optimizer,
            graph,
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
        );
        let _reducer = rt::guard(reducer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(internal_ZoneVector_BasicBlock_ptr_8d3f0::empty(
                    Graph::blocks(graph),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        51,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph->blocks().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        let block = *internal_ZoneVector_BasicBlock_ptr_8d3f0::op_index(Graph::blocks(graph), 0);
        MaglevReducer_MaglevGraphOptimizer::set_current_block(reducer, block);
        MaglevReducer_MaglevGraphOptimizer::set_known_node_aspects(
            reducer,
            KnownNodeAspects::New(Graph::kna_pool(graph)),
        );
        MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_TestBody_Lambda::call(body, reducer, block);
        &mut rt::scoped(PersistentHandlesScope::Detach(&raw mut persistent_scope)).0
            as *mut unique_ptr_PersistentHandles;
    }

    #[inline]
    pub unsafe fn maglev_RunSubgraphTest_Lambda_Lambda_ref_26_e4374(
        this: *mut Self,
        body: *mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_TestBody_Lambda,
    ) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
        let script: *const i8 = c"\n      function f(a) { return a; }\n      %PrepareFunctionForOptimization(f);\n      f(1);\n      (f)\n    ".as_ptr();
        let function = TestWithNativeContext::RunJS_JSFunction(this as *mut TestWithNativeContext, script);
        let mut info = MaglevCompilationInfo::New(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        let mut persistent_scope = rt::room!(PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            &raw mut persistent_scope,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let _persistent_scope = rt::guard(&raw mut persistent_scope);
        rt::large!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevGraphBuilder::Build(graph_builder)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        43,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.Build()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut tracker = rt::room!(ReachableExceptionHandlerTracker);
        ReachableExceptionHandlerTracker::ctor(&raw mut tracker, graph);
        let _tracker = rt::guard(&raw mut tracker);
        rt::large!(kna_processor, RecomputeKnownNodeAspectsProcessor);
        RecomputeKnownNodeAspectsProcessor::ctor(kna_processor, graph, &raw mut tracker);
        let _kna_processor = rt::guard(kna_processor);
        rt::large!(optimizer, MaglevGraphOptimizer);
        MaglevGraphOptimizer::ctor(optimizer, graph, kna_processor, std::ptr::null_mut::<NodeRanges>());
        let _optimizer = rt::guard(optimizer);
        rt::large!(reducer, MaglevReducer_MaglevGraphOptimizer);
        MaglevReducer_MaglevGraphOptimizer::ctor(
            reducer,
            optimizer,
            graph,
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
        );
        let _reducer = rt::guard(reducer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(internal_ZoneVector_BasicBlock_ptr_8d3f0::empty(
                    Graph::blocks(graph),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        51,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph->blocks().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        let block = *internal_ZoneVector_BasicBlock_ptr_8d3f0::op_index(Graph::blocks(graph), 0);
        MaglevReducer_MaglevGraphOptimizer::set_current_block(reducer, block);
        MaglevReducer_MaglevGraphOptimizer::set_known_node_aspects(
            reducer,
            KnownNodeAspects::New(Graph::kna_pool(graph)),
        );
        MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_TestBody_Lambda::call(body, reducer, block);
        &mut rt::scoped(PersistentHandlesScope::Detach(&raw mut persistent_scope)).0
            as *mut unique_ptr_PersistentHandles;
    }

    #[inline]
    pub unsafe fn maglev_RunSubgraphTest_Lambda_Lambda_ref_26_71cea(
        this: *mut Self,
        body: *mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_TestBody_Lambda,
    ) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
        let script: *const i8 = c"\n      function f(a) { return a; }\n      %PrepareFunctionForOptimization(f);\n      f(1);\n      (f)\n    ".as_ptr();
        let function = TestWithNativeContext::RunJS_JSFunction(this as *mut TestWithNativeContext, script);
        let mut info = MaglevCompilationInfo::New(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        let mut persistent_scope = rt::room!(PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            &raw mut persistent_scope,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let _persistent_scope = rt::guard(&raw mut persistent_scope);
        rt::large!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevGraphBuilder::Build(graph_builder)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        43,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.Build()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut tracker = rt::room!(ReachableExceptionHandlerTracker);
        ReachableExceptionHandlerTracker::ctor(&raw mut tracker, graph);
        let _tracker = rt::guard(&raw mut tracker);
        rt::large!(kna_processor, RecomputeKnownNodeAspectsProcessor);
        RecomputeKnownNodeAspectsProcessor::ctor(kna_processor, graph, &raw mut tracker);
        let _kna_processor = rt::guard(kna_processor);
        rt::large!(optimizer, MaglevGraphOptimizer);
        MaglevGraphOptimizer::ctor(optimizer, graph, kna_processor, std::ptr::null_mut::<NodeRanges>());
        let _optimizer = rt::guard(optimizer);
        rt::large!(reducer, MaglevReducer_MaglevGraphOptimizer);
        MaglevReducer_MaglevGraphOptimizer::ctor(
            reducer,
            optimizer,
            graph,
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
        );
        let _reducer = rt::guard(reducer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(internal_ZoneVector_BasicBlock_ptr_8d3f0::empty(
                    Graph::blocks(graph),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        51,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph->blocks().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        let block = *internal_ZoneVector_BasicBlock_ptr_8d3f0::op_index(Graph::blocks(graph), 0);
        MaglevReducer_MaglevGraphOptimizer::set_current_block(reducer, block);
        MaglevReducer_MaglevGraphOptimizer::set_known_node_aspects(
            reducer,
            KnownNodeAspects::New(Graph::kna_pool(graph)),
        );
        MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_TestBody_Lambda::call(
            body, reducer, block,
        );
        &mut rt::scoped(PersistentHandlesScope::Detach(&raw mut persistent_scope)).0
            as *mut unique_ptr_PersistentHandles;
    }

    #[inline]
    pub unsafe fn maglev_RunSubgraphTest_Lambda_Lambda_ref_26_20016(
        this: *mut Self,
        body: *mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_TestBody_Lambda,
    ) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
        let script: *const i8 = c"\n      function f(a) { return a; }\n      %PrepareFunctionForOptimization(f);\n      f(1);\n      (f)\n    ".as_ptr();
        let function = TestWithNativeContext::RunJS_JSFunction(this as *mut TestWithNativeContext, script);
        let mut info = MaglevCompilationInfo::New(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        let mut persistent_scope = rt::room!(PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            &raw mut persistent_scope,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let _persistent_scope = rt::guard(&raw mut persistent_scope);
        rt::large!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevGraphBuilder::Build(graph_builder)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        43,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.Build()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut tracker = rt::room!(ReachableExceptionHandlerTracker);
        ReachableExceptionHandlerTracker::ctor(&raw mut tracker, graph);
        let _tracker = rt::guard(&raw mut tracker);
        rt::large!(kna_processor, RecomputeKnownNodeAspectsProcessor);
        RecomputeKnownNodeAspectsProcessor::ctor(kna_processor, graph, &raw mut tracker);
        let _kna_processor = rt::guard(kna_processor);
        rt::large!(optimizer, MaglevGraphOptimizer);
        MaglevGraphOptimizer::ctor(optimizer, graph, kna_processor, std::ptr::null_mut::<NodeRanges>());
        let _optimizer = rt::guard(optimizer);
        rt::large!(reducer, MaglevReducer_MaglevGraphOptimizer);
        MaglevReducer_MaglevGraphOptimizer::ctor(
            reducer,
            optimizer,
            graph,
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
        );
        let _reducer = rt::guard(reducer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(internal_ZoneVector_BasicBlock_ptr_8d3f0::empty(
                    Graph::blocks(graph),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        51,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph->blocks().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        let block = *internal_ZoneVector_BasicBlock_ptr_8d3f0::op_index(Graph::blocks(graph), 0);
        MaglevReducer_MaglevGraphOptimizer::set_current_block(reducer, block);
        MaglevReducer_MaglevGraphOptimizer::set_known_node_aspects(
            reducer,
            KnownNodeAspects::New(Graph::kna_pool(graph)),
        );
        MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_TestBody_Lambda::call(
            body, reducer, block,
        );
        &mut rt::scoped(PersistentHandlesScope::Detach(&raw mut persistent_scope)).0
            as *mut unique_ptr_PersistentHandles;
    }

    #[inline]
    pub unsafe fn maglev_RunSubgraphTest_Lambda_Lambda_ref_26_a8008(
        this: *mut Self,
        body: *mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test_TestBody_Lambda,
    ) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
        let script: *const i8 = c"\n      function f(a) { return a; }\n      %PrepareFunctionForOptimization(f);\n      f(1);\n      (f)\n    ".as_ptr();
        let function = TestWithNativeContext::RunJS_JSFunction(this as *mut TestWithNativeContext, script);
        let mut info = MaglevCompilationInfo::New(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        let mut persistent_scope = rt::room!(PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            &raw mut persistent_scope,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let _persistent_scope = rt::guard(&raw mut persistent_scope);
        rt::large!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevGraphBuilder::Build(graph_builder)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        43,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.Build()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut tracker = rt::room!(ReachableExceptionHandlerTracker);
        ReachableExceptionHandlerTracker::ctor(&raw mut tracker, graph);
        let _tracker = rt::guard(&raw mut tracker);
        rt::large!(kna_processor, RecomputeKnownNodeAspectsProcessor);
        RecomputeKnownNodeAspectsProcessor::ctor(kna_processor, graph, &raw mut tracker);
        let _kna_processor = rt::guard(kna_processor);
        rt::large!(optimizer, MaglevGraphOptimizer);
        MaglevGraphOptimizer::ctor(optimizer, graph, kna_processor, std::ptr::null_mut::<NodeRanges>());
        let _optimizer = rt::guard(optimizer);
        rt::large!(reducer, MaglevReducer_MaglevGraphOptimizer);
        MaglevReducer_MaglevGraphOptimizer::ctor(
            reducer,
            optimizer,
            graph,
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
        );
        let _reducer = rt::guard(reducer);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(internal_ZoneVector_BasicBlock_ptr_8d3f0::empty(
                    Graph::blocks(graph),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        51,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph->blocks().empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        let block = *internal_ZoneVector_BasicBlock_ptr_8d3f0::op_index(Graph::blocks(graph), 0);
        MaglevReducer_MaglevGraphOptimizer::set_current_block(reducer, block);
        MaglevReducer_MaglevGraphOptimizer::set_known_node_aspects(
            reducer,
            KnownNodeAspects::New(Graph::kna_pool(graph)),
        );
        MaglevGraphProcessorTest_SubgraphAbruptExit_Test_TestBody_Lambda::call(body, reducer, block);
        &mut rt::scoped(PersistentHandlesScope::Detach(&raw mut persistent_scope)).0
            as *mut unique_ptr_PersistentHandles;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EventRecorder {
    pub log: vector_string,
}

impl rt::Destroy for EventRecorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut EventRecorder) { EventRecorder::dtor(this) }
}

impl EventRecorder {
    #[inline]
    pub unsafe fn new() -> Self { Self { log: vector_string::__Cr_new_5aa64() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_string::__Cr_dtor_617c0(&raw mut (*this).log); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FirstBackwardProcessor {
    pub recorder_: *mut EventRecorder,
}

impl FirstBackwardProcessor {
    #[inline]
    pub unsafe fn new(recorder: *mut EventRecorder) -> Self { Self { recorder_: recorder } }

    #[inline]
    pub unsafe fn PreProcessGraph(this: *mut Self, graph: *mut Graph) {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::PreProcessGraph".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn PostProcessGraph(this: *mut Self, graph: *mut Graph) {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::PostProcessGraph".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::PreProcessBasicBlock".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::PostProcessBasicBlock".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Abort(this: *mut Self, node: *mut Abort) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocateElementsArray(this: *mut Self, node: *mut AllocateElementsArray) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocationBlock(this: *mut Self, node: *mut AllocationBlock) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsElements(this: *mut Self, node: *mut ArgumentsElements) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsLength(this: *mut Self, node: *mut ArgumentsLength) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertEscapeAnalysisElided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertInt32(this: *mut Self, node: *mut AssertInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertPeeled(this: *mut Self, node: *mut AssertPeeled) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertRangeFloat64(this: *mut Self, node: *mut AssertRangeFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertRangeInt32(this: *mut Self, node: *mut AssertRangeInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeMap(this: *mut Self, node: *mut AssumeMap) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeType(this: *mut Self, node: *mut AssumeType) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntBinaryOperation(this: *mut Self, node: *mut BigIntBinaryOperation) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntCompare(this: *mut Self, node: *mut BigIntCompare) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntNegate(this: *mut Self, node: *mut BigIntNegate) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64Compare(this: *mut Self, node: *mut BranchIfFloat64Compare) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsHole(this: *mut Self, node: *mut BranchIfFloat64IsHole) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_a95d(this: *mut Self, node: *mut BranchIfHoleyFloat64ToBooleanTrue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32BitwiseAndNonZero(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32Compare(this: *mut Self, node: *mut BranchIfInt32Compare) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfIntPtrToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfJSReceiver(this: *mut Self, node: *mut BranchIfJSReceiver) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfReferenceEqual(this: *mut Self, node: *mut BranchIfReferenceEqual) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfRootConstant(this: *mut Self, node: *mut BranchIfRootConstant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfSmi(this: *mut Self, node: *mut BranchIfSmi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfToBooleanTrue(this: *mut Self, node: *mut BranchIfToBooleanTrue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfTypedArrayBounds(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUint32Compare(this: *mut Self, node: *mut BranchIfUint32Compare) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndefinedOrNull(
        this: *mut Self,
        node: *mut BranchIfUndefinedOrNull,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndetectable(this: *mut Self, node: *mut BranchIfUndetectable) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringFromCharCode(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_1cf3(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Call(this: *mut Self, node: *mut Call) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallBuiltin(this: *mut Self, node: *mut CallBuiltin) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallForwardVarargs(this: *mut Self, node: *mut CallForwardVarargs) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownApiFunction(this: *mut Self, node: *mut CallKnownApiFunction) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownBuiltin(this: *mut Self, node: *mut CallKnownBuiltin) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownJSFunction(this: *mut Self, node: *mut CallKnownJSFunction) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallRuntime(this: *mut Self, node: *mut CallRuntime) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallSelf(this: *mut Self, node: *mut CallSelf) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithArrayLike(this: *mut Self, node: *mut CallWithArrayLike) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithSpread(this: *mut Self, node: *mut CallWithSpread) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToFloat64(this: *mut Self, node: *mut ChangeInt32ToFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeIntPtrToFloat64(this: *mut Self, node: *mut ChangeIntPtrToFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToFloat64(this: *mut Self, node: *mut ChangeUint32ToFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckCacheIndicesNotCleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckConstructResult(this: *mut Self, node: *mut CheckConstructResult) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDerivedConstructResult(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDetectableCallable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDynamicValue(this: *mut Self, node: *mut CheckDynamicValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64IsSmi(this: *mut Self, node: *mut CheckFloat64IsSmi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64SameValue(this: *mut Self, node: *mut CheckFloat64SameValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHeapObject(this: *mut Self, node: *mut CheckHeapObject) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHoleyFloat64IsSmi(this: *mut Self, node: *mut CheckHoleyFloat64IsSmi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_8097(this: *mut Self, node: *mut CheckHoleyFloat64NotHoleOrUndefined) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHomomorphicMap(this: *mut Self, node: *mut CheckHomomorphicMap) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInstanceType(this: *mut Self, node: *mut CheckInstanceType) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32Condition(this: *mut Self, node: *mut CheckInt32Condition) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32IsSmi(this: *mut Self, node: *mut CheckInt32IsSmi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckIntPtrIsSmi(this: *mut Self, node: *mut CheckIntPtrIsSmi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSDataViewBounds(this: *mut Self, node: *mut CheckJSDataViewBounds) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaglevType(this: *mut Self, node: *mut CheckMaglevType) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaps(this: *mut Self, node: *mut CheckMaps) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithAlreadyLoadedMap(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigration(this: *mut Self, node: *mut CheckMapsWithMigration) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotHole(this: *mut Self, node: *mut CheckNotHole) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotUndefined(this: *mut Self, node: *mut CheckNotUndefined) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNumber(this: *mut Self, node: *mut CheckNumber) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSmi(this: *mut Self, node: *mut CheckSmi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckString(this: *mut Self, node: *mut CheckString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrOddball(this: *mut Self, node: *mut CheckStringOrOddball) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSymbol(this: *mut Self, node: *mut CheckSymbol) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayBounds(this: *mut Self, node: *mut CheckTypedArrayBounds) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayValid(this: *mut Self, node: *mut CheckTypedArrayValid) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckUint32IsSmi(this: *mut Self, node: *mut CheckUint32IsSmi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValue(this: *mut Self, node: *mut CheckValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsInt32(this: *mut Self, node: *mut CheckValueEqualsInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsString(this: *mut Self, node: *mut CheckValueEqualsString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToInt32(this: *mut Self, node: *mut CheckedFloat64ToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToUint32(this: *mut Self, node: *mut CheckedFloat64ToUint32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_9102(this: *mut Self, node: *mut CheckedHoleyFloat64ToSmiSizedInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInt32ToUint32(this: *mut Self, node: *mut CheckedInt32ToUint32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToInt32(this: *mut Self, node: *mut CheckedIntPtrToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToUint32(this: *mut Self, node: *mut CheckedIntPtrToUint32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_6672(this: *mut Self, node: *mut CheckedNumberOrOddballToHoleyFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ed71(this: *mut Self, node: *mut CheckedNumberOrOddballToUint8Clamped) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToFloat64(this: *mut Self, node: *mut CheckedNumberToFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToInt32(this: *mut Self, node: *mut CheckedNumberToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedObjectToIndex(this: *mut Self, node: *mut CheckedObjectToIndex) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiDecrement(this: *mut Self, node: *mut CheckedSmiDecrement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiIncrement(this: *mut Self, node: *mut CheckedSmiIncrement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiSizedInt32(this: *mut Self, node: *mut CheckedSmiSizedInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagFloat64(this: *mut Self, node: *mut CheckedSmiTagFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagInt32(this: *mut Self, node: *mut CheckedSmiTagInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagIntPtr(this: *mut Self, node: *mut CheckedSmiTagIntPtr) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagUint32(this: *mut Self, node: *mut CheckedSmiTagUint32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiUntag(this: *mut Self, node: *mut CheckedSmiUntag) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedUint32ToInt32(this: *mut Self, node: *mut CheckedUint32ToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckpointedJump(this: *mut Self, node: *mut CheckpointedJump) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConsStringMap(this: *mut Self, node: *mut ConsStringMap) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstantGapMove(this: *mut Self, node: *mut ConstantGapMove) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Construct(this: *mut Self, node: *mut Construct) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructForwardVarargs(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructWithSpread(this: *mut Self, node: *mut ConstructWithSpread) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertHoleToUndefined(this: *mut Self, node: *mut ConvertHoleToUndefined) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertReceiver(this: *mut Self, node: *mut ConvertReceiver) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateArrayLiteral(this: *mut Self, node: *mut CreateArrayLiteral) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateClosure(this: *mut Self, node: *mut CreateClosure) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFastArrayElements(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFunctionContext(this: *mut Self, node: *mut CreateFunctionContext) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateObjectLiteral(this: *mut Self, node: *mut CreateObjectLiteral) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateRegExpLiteral(this: *mut Self, node: *mut CreateRegExpLiteral) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowArrayLiteral(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowObjectLiteral(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Dead(this: *mut Self, node: *mut Dead) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeadValue(this: *mut Self, node: *mut DeadValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DebugBreak(this: *mut Self, node: *mut DebugBreak) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineKeyedOwnGeneric(this: *mut Self, node: *mut DefineKeyedOwnGeneric) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineNamedOwnGeneric(this: *mut Self, node: *mut DefineNamedOwnGeneric) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeleteProperty(this: *mut Self, node: *mut DeleteProperty) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Deopt(this: *mut Self, node: *mut Deopt) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_EnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ExtendPropertiesBackingStore(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FastCreateClosure(this: *mut Self, node: *mut FastCreateClosure) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Abs(this: *mut Self, node: *mut Float64Abs) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Add(this: *mut Self, node: *mut Float64Add) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Compare(this: *mut Self, node: *mut Float64Compare) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Constant(this: *mut Self, node: *mut Float64Constant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64CountLeadingZeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Divide(this: *mut Self, node: *mut Float64Divide) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Exponentiate(this: *mut Self, node: *mut Float64Exponentiate) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Binary(this: *mut Self, node: *mut Float64Ieee754Binary) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Unary(this: *mut Self, node: *mut Float64Ieee754Unary) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Max(this: *mut Self, node: *mut Float64Max) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Min(this: *mut Self, node: *mut Float64Min) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Modulus(this: *mut Self, node: *mut Float64Modulus) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Multiply(this: *mut Self, node: *mut Float64Multiply) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Negate(this: *mut Self, node: *mut Float64Negate) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Round(this: *mut Self, node: *mut Float64Round) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64RoundToFloat32(this: *mut Self, node: *mut Float64RoundToFloat32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64SameValue(this: *mut Self, node: *mut Float64SameValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64SpeculateSafeAdd(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Sqrt(this: *mut Self, node: *mut Float64Sqrt) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Subtract(this: *mut Self, node: *mut Float64Subtract) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToBoolean(this: *mut Self, node: *mut Float64ToBoolean) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToSilencedFloat64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToString(this: *mut Self, node: *mut Float64ToString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToTagged(this: *mut Self, node: *mut Float64ToTagged) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToUint8Clamped(this: *mut Self, node: *mut Float64ToUint8Clamped) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInNext(this: *mut Self, node: *mut ForInNext) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInPrepare(this: *mut Self, node: *mut ForInPrepare) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FulfillPromise(this: *mut Self, node: *mut FulfillPromise) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FunctionEntryStackCheck(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GapMove(this: *mut Self, node: *mut GapMove) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorRestoreRegister(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorStore(this: *mut Self, node: *mut GeneratorStore) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericAdd(this: *mut Self, node: *mut GenericAdd) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseAnd(this: *mut Self, node: *mut GenericBitwiseAnd) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseNot(this: *mut Self, node: *mut GenericBitwiseNot) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseOr(this: *mut Self, node: *mut GenericBitwiseOr) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseXor(this: *mut Self, node: *mut GenericBitwiseXor) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDecrement(this: *mut Self, node: *mut GenericDecrement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDivide(this: *mut Self, node: *mut GenericDivide) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericEqual(this: *mut Self, node: *mut GenericEqual) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericExponentiate(this: *mut Self, node: *mut GenericExponentiate) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThan(this: *mut Self, node: *mut GenericGreaterThan) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThanOrEqual(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericIncrement(this: *mut Self, node: *mut GenericIncrement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThan(this: *mut Self, node: *mut GenericLessThan) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThanOrEqual(this: *mut Self, node: *mut GenericLessThanOrEqual) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericModulus(this: *mut Self, node: *mut GenericModulus) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericMultiply(this: *mut Self, node: *mut GenericMultiply) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericNegate(this: *mut Self, node: *mut GenericNegate) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftLeft(this: *mut Self, node: *mut GenericShiftLeft) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRight(this: *mut Self, node: *mut GenericShiftRight) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRightLogical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericStrictEqual(this: *mut Self, node: *mut GenericStrictEqual) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericSubtract(this: *mut Self, node: *mut GenericSubtract) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_d2b3(this: *mut Self, node: *mut GetContinuationPreservedEmbedderData) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetIterator(this: *mut Self, node: *mut GetIterator) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetKeyedGeneric(this: *mut Self, node: *mut GetKeyedGeneric) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetSecondReturnedValue(this: *mut Self, node: *mut GetSecondReturnedValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetTemplateObject(this: *mut Self, node: *mut GetTemplateObject) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HandleNoHeapWritesInterrupt(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HasInPrototypeChain(this: *mut Self, node: *mut HasInPrototypeChain) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HeapConstant(this: *mut Self, node: *mut HeapConstant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64Constant(this: *mut Self, node: *mut HoleyFloat64Constant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64ToTagged(this: *mut Self, node: *mut HoleyFloat64ToTagged) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Identity(this: *mut Self, node: *mut Identity) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InitialValue(this: *mut Self, node: *mut InitialValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InlinedAllocation(this: *mut Self, node: *mut InlinedAllocation) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AbsWithOverflow(this: *mut Self, node: *mut Int32AbsWithOverflow) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Add(this: *mut Self, node: *mut Int32Add) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AddWithOverflow(this: *mut Self, node: *mut Int32AddWithOverflow) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseAnd(this: *mut Self, node: *mut Int32BitwiseAnd) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseNot(this: *mut Self, node: *mut Int32BitwiseNot) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseOr(this: *mut Self, node: *mut Int32BitwiseOr) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseXor(this: *mut Self, node: *mut Int32BitwiseXor) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Compare(this: *mut Self, node: *mut Int32Compare) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Constant(this: *mut Self, node: *mut Int32Constant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32CountLeadingZeros(this: *mut Self, node: *mut Int32CountLeadingZeros) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Decrement(this: *mut Self, node: *mut Int32Decrement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DecrementWithOverflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Divide(this: *mut Self, node: *mut Int32Divide) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DivideWithOverflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Increment(this: *mut Self, node: *mut Int32Increment) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32IncrementWithOverflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ModulusWithOverflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Multiply(this: *mut Self, node: *mut Int32Multiply) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyOverflownBits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyWithOverflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32NegateWithOverflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftLeft(this: *mut Self, node: *mut Int32ShiftLeft) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRight(this: *mut Self, node: *mut Int32ShiftRight) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRightLogical(this: *mut Self, node: *mut Int32ShiftRightLogical) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Subtract(this: *mut Self, node: *mut Int32Subtract) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32SubtractWithOverflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToBoolean(this: *mut Self, node: *mut Int32ToBoolean) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToNumber(this: *mut Self, node: *mut Int32ToNumber) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToString(this: *mut Self, node: *mut Int32ToString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToUint8Clamped(this: *mut Self, node: *mut Int32ToUint8Clamped) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrConstant(this: *mut Self, node: *mut IntPtrConstant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToBoolean(this: *mut Self, node: *mut IntPtrToBoolean) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToNumber(this: *mut Self, node: *mut IntPtrToNumber) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Jump(this: *mut Self, node: *mut Jump) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_JumpLoop(this: *mut Self, node: *mut JumpLoop) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlot(this: *mut Self, node: *mut LoadContextSlot) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlotNoCells(this: *mut Self, node: *mut LoadContextSlotNoCells) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewByteLength(this: *mut Self, node: *mut LoadDataViewByteLength) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewDataPointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDictionaryField(this: *mut Self, node: *mut LoadDictionaryField) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_b5b6(this: *mut Self, node: *mut LoadDoubleConstantTypedArrayElement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleDataViewElement(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadEnumCacheLength(this: *mut Self, node: *mut LoadEnumCacheLength) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedArrayElement(this: *mut Self, node: *mut LoadFixedArrayElement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFloat64(this: *mut Self, node: *mut LoadFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadGlobal(this: *mut Self, node: *mut LoadGlobal) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadHoleyFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32(this: *mut Self, node: *mut LoadInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32DataViewElement(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedFromSuperGeneric(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedGeneric(this: *mut Self, node: *mut LoadNamedGeneric) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_37f2(this: *mut Self, node: *mut LoadSignedIntConstantTypedArrayElement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadSignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedField(this: *mut Self, node: *mut LoadTaggedField) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedFieldByFieldIndex(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTypedArrayLength(this: *mut Self, node: *mut LoadTypedArrayLength) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUint32DataViewElement(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_22d0(this: *mut Self, node: *mut LoadUnsignedIntConstantTypedArrayElement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LogicalNot(this: *mut Self, node: *mut LogicalNot) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MajorGCForCompilerTesting(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGet(this: *mut Self, node: *mut MapPrototypeGet) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGetInt32Key(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MaybeGrowFastElements(this: *mut Self, node: *mut MaybeGrowFastElements) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MigrateMapIfNeeded(this: *mut Self, node: *mut MigrateMapIfNeeded) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NewConsString(this: *mut Self, node: *mut NewConsString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NumberToString(this: *mut Self, node: *mut NumberToString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ObjectIsArray(this: *mut Self, node: *mut ObjectIsArray) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Phi(this: *mut Self, node: *mut Phi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ProcessWasmArgument(this: *mut Self, node: *mut ProcessWasmArgument) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForReturn(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RegisterInput(this: *mut Self, node: *mut RegisterInput) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RestLength(this: *mut Self, node: *mut RestLength) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Retain(this: *mut Self, node: *mut Retain) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Return(this: *mut Self, node: *mut Return) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReturnedValue(this: *mut Self, node: *mut ReturnedValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RootConstant(this: *mut Self, node: *mut RootConstant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_104a(this: *mut Self, node: *mut SetContinuationPreservedEmbedderData) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetKeyedGeneric(this: *mut Self, node: *mut SetKeyedGeneric) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetNamedGeneric(this: *mut Self, node: *mut SetNamedGeneric) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPendingMessage(this: *mut Self, node: *mut SetPendingMessage) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPrototypeHas(this: *mut Self, node: *mut SetPrototypeHas) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SmiConstant(this: *mut Self, node: *mut SmiConstant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SmiToString(this: *mut Self, node: *mut SmiToString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreContextSlotWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_eea6(this: *mut Self, node: *mut StoreDoubleConstantTypedArrayElement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleDataViewElement(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_4c30(this: *mut Self, node: *mut StoreFixedArrayElementNoWriteBarrier) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_c2d8(this: *mut Self, node: *mut StoreFixedArrayElementWithWriteBarrier) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayHole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_97f9(this: *mut Self, node: *mut StoreFixedHoleyDoubleArrayElement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64(this: *mut Self, node: *mut StoreFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64ContextCell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreGlobal(this: *mut Self, node: *mut StoreGlobal) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInArrayLiteralGeneric(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32(this: *mut Self, node: *mut StoreInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32ContextCell(this: *mut Self, node: *mut StoreInt32ContextCell) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32DataViewElement(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_487a(this: *mut Self, node: *mut StoreIntConstantTypedArrayElement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreIntTypedArrayElement(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreMap(this: *mut Self, node: *mut StoreMap) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreSmiContextCell(this: *mut Self, node: *mut StoreSmiContextCell) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_cf56(this: *mut Self, node: *mut StoreTrustedPointerFieldWithWriteBarrier) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringAt(this: *mut Self, node: *mut StringAt) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringConcat(this: *mut Self, node: *mut StringConcat) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringEqual(this: *mut Self, node: *mut StringEqual) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringIndexOf(this: *mut Self, node: *mut StringIndexOf) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLength(this: *mut Self, node: *mut StringLength) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLocaleCompareIntl(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSlice(this: *mut Self, node: *mut StringSlice) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSubstring(this: *mut Self, node: *mut StringSubstring) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Switch(this: *mut Self, node: *mut Switch) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedCountLeadingZeros(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedEqual(this: *mut Self, node: *mut TaggedEqual) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedIndexConstant(this: *mut Self, node: *mut TaggedIndexConstant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedNotEqual(this: *mut Self, node: *mut TaggedNotEqual) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestInstanceOf(this: *mut Self, node: *mut TestInstanceOf) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestTypeOf(this: *mut Self, node: *mut TestTypeOf) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestUndetectable(this: *mut Self, node: *mut TestUndetectable) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Throw(this: *mut Self, node: *mut Throw) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotCallable(this: *mut Self, node: *mut ThrowIfNotCallable) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotSuperConstructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowReferenceErrorIfTdzHole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_2577(this: *mut Self, node: *mut ThrowSuperAlreadyCalledIfNotTdzHole) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowSuperNotCalledIfTdzHole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToBoolean(this: *mut Self, node: *mut ToBoolean) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToBooleanLogicalNot(this: *mut Self, node: *mut ToBooleanLogicalNot) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToName(this: *mut Self, node: *mut ToName) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToNumberOrNumeric(this: *mut Self, node: *mut ToNumberOrNumeric) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToObject(this: *mut Self, node: *mut ToObject) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToString(this: *mut Self, node: *mut ToString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionAndStoreArrayElement(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKind(this: *mut Self, node: *mut TransitionElementsKind) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Trap(this: *mut Self, node: *mut Trap) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_fbf0(this: *mut Self, node: *mut TruncateCheckedNumberAsSafeIntToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_790d(this: *mut Self, node: *mut TruncateCheckedNumberOrOddballToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64AsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64ToInt32(this: *mut Self, node: *mut TruncateFloat64ToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_4d84(this: *mut Self, node: *mut TruncateHoleyFloat64AsSafeIntToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateUint32ToInt32(this: *mut Self, node: *mut TruncateUint32ToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_2456(this: *mut Self, node: *mut TruncateUnsafeNumberAsSafeIntToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_b88b(this: *mut Self, node: *mut TruncateUnsafeNumberOrOddballToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TrustedConstant(this: *mut Self, node: *mut TrustedConstant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TurbofanStaticAssert(this: *mut Self, node: *mut TurbofanStaticAssert) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32Constant(this: *mut Self, node: *mut Uint32Constant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToNumber(this: *mut Self, node: *mut Uint32ToNumber) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToUint8Clamped(this: *mut Self, node: *mut Uint32ToUint8Clamped) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToInt32(this: *mut Self, node: *mut UnsafeFloat64ToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeInt32ToUint32(this: *mut Self, node: *mut UnsafeInt32ToUint32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_dabc(this: *mut Self, node: *mut UnsafeNumberOrOddballToHoleyFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberToFloat64(this: *mut Self, node: *mut UnsafeNumberToFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagFloat64(this: *mut Self, node: *mut UnsafeSmiTagFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagInt32(this: *mut Self, node: *mut UnsafeSmiTagInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagIntPtr(this: *mut Self, node: *mut UnsafeSmiTagIntPtr) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagUint32(this: *mut Self, node: *mut UnsafeSmiTagUint32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiUntag(this: *mut Self, node: *mut UnsafeSmiUntag) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnwrapStringWrapper(this: *mut Self, node: *mut UnwrapStringWrapper) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UpdateJSArrayLength(this: *mut Self, node: *mut UpdateJSArrayLength) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_VirtualObject(this: *mut Self, node: *mut VirtualObject) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_WeakMapPrototypeGet(this: *mut Self, node: *mut WeakMapPrototypeGet) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"First::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SecondBackwardProcessor {
    pub recorder_: *mut EventRecorder,
}

impl SecondBackwardProcessor {
    #[inline]
    pub unsafe fn new(recorder: *mut EventRecorder) -> Self { Self { recorder_: recorder } }

    #[inline]
    pub unsafe fn PreProcessGraph(this: *mut Self, graph: *mut Graph) {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::PreProcessGraph".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn PostProcessGraph(this: *mut Self, graph: *mut Graph) {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::PostProcessGraph".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::PreProcessBasicBlock".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::PostProcessBasicBlock".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        block_process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Abort(this: *mut Self, node: *mut Abort) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocateElementsArray(this: *mut Self, node: *mut AllocateElementsArray) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AllocationBlock(this: *mut Self, node: *mut AllocationBlock) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsElements(this: *mut Self, node: *mut ArgumentsElements) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ArgumentsLength(this: *mut Self, node: *mut ArgumentsLength) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertEscapeAnalysisElided(
        this: *mut Self,
        node: *mut AssertEscapeAnalysisElided,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertInt32(this: *mut Self, node: *mut AssertInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertPeeled(this: *mut Self, node: *mut AssertPeeled) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertRangeFloat64(this: *mut Self, node: *mut AssertRangeFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssertRangeInt32(this: *mut Self, node: *mut AssertRangeInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeMap(this: *mut Self, node: *mut AssumeMap) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeType(this: *mut Self, node: *mut AssumeType) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntBinaryOperation(this: *mut Self, node: *mut BigIntBinaryOperation) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntCompare(this: *mut Self, node: *mut BigIntCompare) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BigIntNegate(this: *mut Self, node: *mut BigIntNegate) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64Compare(this: *mut Self, node: *mut BranchIfFloat64Compare) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsHole(this: *mut Self, node: *mut BranchIfFloat64IsHole) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut BranchIfFloat64IsUndefinedOrHole,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfFloat64ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfFloat64ToBooleanTrue,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_a339(this: *mut Self, node: *mut BranchIfHoleyFloat64ToBooleanTrue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32BitwiseAndNonZero(
        this: *mut Self,
        node: *mut BranchIfInt32BitwiseAndNonZero,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32Compare(this: *mut Self, node: *mut BranchIfInt32Compare) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfInt32ToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfInt32ToBooleanTrue,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfIntPtrToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfIntPtrToBooleanTrue,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfJSReceiver(this: *mut Self, node: *mut BranchIfJSReceiver) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfReferenceEqual(this: *mut Self, node: *mut BranchIfReferenceEqual) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfRootConstant(this: *mut Self, node: *mut BranchIfRootConstant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfSmi(this: *mut Self, node: *mut BranchIfSmi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfToBooleanTrue(this: *mut Self, node: *mut BranchIfToBooleanTrue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfTypedArrayBounds(
        this: *mut Self,
        node: *mut BranchIfTypedArrayBounds,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUint32Compare(this: *mut Self, node: *mut BranchIfUint32Compare) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndefinedOrNull(
        this: *mut Self,
        node: *mut BranchIfUndefinedOrNull,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BranchIfUndetectable(this: *mut Self, node: *mut BranchIfUndetectable) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_BuiltinStringFromCharCode(
        this: *mut Self,
        node: *mut BuiltinStringFromCharCode,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_0aba(
        this: *mut Self,
        node: *mut BuiltinStringPrototypeCharCodeOrCodePointAt,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Call(this: *mut Self, node: *mut Call) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallBuiltin(this: *mut Self, node: *mut CallBuiltin) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallForwardVarargs(this: *mut Self, node: *mut CallForwardVarargs) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownApiFunction(this: *mut Self, node: *mut CallKnownApiFunction) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownBuiltin(this: *mut Self, node: *mut CallKnownBuiltin) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallKnownJSFunction(this: *mut Self, node: *mut CallKnownJSFunction) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallRuntime(this: *mut Self, node: *mut CallRuntime) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallSelf(this: *mut Self, node: *mut CallSelf) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithArrayLike(this: *mut Self, node: *mut CallWithArrayLike) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CallWithSpread(this: *mut Self, node: *mut CallWithSpread) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeFloat64ToHoleyFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToFloat64(this: *mut Self, node: *mut ChangeInt32ToFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeInt32ToHoleyFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeIntPtrToFloat64(this: *mut Self, node: *mut ChangeIntPtrToFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToFloat64(this: *mut Self, node: *mut ChangeUint32ToFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ChangeUint32ToHoleyFloat64(
        this: *mut Self,
        node: *mut ChangeUint32ToHoleyFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckCacheIndicesNotCleared(
        this: *mut Self,
        node: *mut CheckCacheIndicesNotCleared,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckConstructResult(this: *mut Self, node: *mut CheckConstructResult) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDerivedConstructResult(
        this: *mut Self,
        node: *mut CheckDerivedConstructResult,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDetectableCallable(
        this: *mut Self,
        node: *mut CheckDetectableCallable,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckDynamicValue(this: *mut Self, node: *mut CheckDynamicValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64IsSmi(this: *mut Self, node: *mut CheckFloat64IsSmi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckFloat64SameValue(this: *mut Self, node: *mut CheckFloat64SameValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHeapObject(this: *mut Self, node: *mut CheckHeapObject) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHoleyFloat64IsSmi(this: *mut Self, node: *mut CheckHoleyFloat64IsSmi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_f06f(this: *mut Self, node: *mut CheckHoleyFloat64NotHoleOrUndefined) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckHomomorphicMap(this: *mut Self, node: *mut CheckHomomorphicMap) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInstanceType(this: *mut Self, node: *mut CheckInstanceType) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32Condition(this: *mut Self, node: *mut CheckInt32Condition) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckInt32IsSmi(this: *mut Self, node: *mut CheckInt32IsSmi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckIntPtrIsSmi(this: *mut Self, node: *mut CheckIntPtrIsSmi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSDataViewBounds(this: *mut Self, node: *mut CheckJSDataViewBounds) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckJSReceiverOrNullOrUndefined(
        this: *mut Self,
        node: *mut CheckJSReceiverOrNullOrUndefined,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaglevType(this: *mut Self, node: *mut CheckMaglevType) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMaps(this: *mut Self, node: *mut CheckMaps) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithAlreadyLoadedMap(
        this: *mut Self,
        node: *mut CheckMapsWithAlreadyLoadedMap,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigration(this: *mut Self, node: *mut CheckMapsWithMigration) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckMapsWithMigrationAndDeopt(
        this: *mut Self,
        node: *mut CheckMapsWithMigrationAndDeopt,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotHole(this: *mut Self, node: *mut CheckNotHole) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNotUndefined(this: *mut Self, node: *mut CheckNotUndefined) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckNumber(this: *mut Self, node: *mut CheckNumber) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSmi(this: *mut Self, node: *mut CheckSmi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckString(this: *mut Self, node: *mut CheckString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrOddball(this: *mut Self, node: *mut CheckStringOrOddball) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckStringOrStringWrapper(
        this: *mut Self,
        node: *mut CheckStringOrStringWrapper,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckSymbol(this: *mut Self, node: *mut CheckSymbol) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayBounds(this: *mut Self, node: *mut CheckTypedArrayBounds) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckTypedArrayValid(this: *mut Self, node: *mut CheckTypedArrayValid) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckUint32IsSmi(this: *mut Self, node: *mut CheckUint32IsSmi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValue(this: *mut Self, node: *mut CheckValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsInt32(this: *mut Self, node: *mut CheckValueEqualsInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckValueEqualsString(this: *mut Self, node: *mut CheckValueEqualsString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToInt32(this: *mut Self, node: *mut CheckedFloat64ToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToSmiSizedInt32(
        this: *mut Self,
        node: *mut CheckedFloat64ToSmiSizedInt32,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedFloat64ToUint32(this: *mut Self, node: *mut CheckedFloat64ToUint32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToInt32,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_b060(this: *mut Self, node: *mut CheckedHoleyFloat64ToSmiSizedInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedHoleyFloat64ToUint32(
        this: *mut Self,
        node: *mut CheckedHoleyFloat64ToUint32,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInt32ToUint32(this: *mut Self, node: *mut CheckedInt32ToUint32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToInt32(this: *mut Self, node: *mut CheckedIntPtrToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedIntPtrToUint32(this: *mut Self, node: *mut CheckedIntPtrToUint32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedInternalizedString(
        this: *mut Self,
        node: *mut CheckedInternalizedString,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_e2ab(this: *mut Self, node: *mut CheckedNumberOrOddballToHoleyFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_7b4c(this: *mut Self, node: *mut CheckedNumberOrOddballToUint8Clamped) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToFloat64(this: *mut Self, node: *mut CheckedNumberToFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedNumberToInt32(this: *mut Self, node: *mut CheckedNumberToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedObjectToIndex(this: *mut Self, node: *mut CheckedObjectToIndex) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiDecrement(this: *mut Self, node: *mut CheckedSmiDecrement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiIncrement(this: *mut Self, node: *mut CheckedSmiIncrement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiSizedInt32(this: *mut Self, node: *mut CheckedSmiSizedInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagFloat64(this: *mut Self, node: *mut CheckedSmiTagFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut CheckedSmiTagHoleyFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagInt32(this: *mut Self, node: *mut CheckedSmiTagInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagIntPtr(this: *mut Self, node: *mut CheckedSmiTagIntPtr) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiTagUint32(this: *mut Self, node: *mut CheckedSmiTagUint32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedSmiUntag(this: *mut Self, node: *mut CheckedSmiUntag) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckedUint32ToInt32(this: *mut Self, node: *mut CheckedUint32ToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CheckpointedJump(this: *mut Self, node: *mut CheckpointedJump) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConsStringMap(this: *mut Self, node: *mut ConsStringMap) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstantGapMove(this: *mut Self, node: *mut ConstantGapMove) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Construct(this: *mut Self, node: *mut Construct) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructForwardVarargs(
        this: *mut Self,
        node: *mut ConstructForwardVarargs,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConstructWithSpread(this: *mut Self, node: *mut ConstructWithSpread) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertHoleToUndefined(this: *mut Self, node: *mut ConvertHoleToUndefined) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ConvertReceiver(this: *mut Self, node: *mut ConvertReceiver) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateArrayLiteral(this: *mut Self, node: *mut CreateArrayLiteral) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateClosure(this: *mut Self, node: *mut CreateClosure) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFastArrayElements(
        this: *mut Self,
        node: *mut CreateFastArrayElements,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateFunctionContext(this: *mut Self, node: *mut CreateFunctionContext) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateObjectLiteral(this: *mut Self, node: *mut CreateObjectLiteral) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateRegExpLiteral(this: *mut Self, node: *mut CreateRegExpLiteral) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowArrayLiteral(
        this: *mut Self,
        node: *mut CreateShallowArrayLiteral,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_CreateShallowObjectLiteral(
        this: *mut Self,
        node: *mut CreateShallowObjectLiteral,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Dead(this: *mut Self, node: *mut Dead) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeadValue(this: *mut Self, node: *mut DeadValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DebugBreak(this: *mut Self, node: *mut DebugBreak) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineKeyedOwnGeneric(this: *mut Self, node: *mut DefineKeyedOwnGeneric) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DefineNamedOwnGeneric(this: *mut Self, node: *mut DefineNamedOwnGeneric) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_DeleteProperty(this: *mut Self, node: *mut DeleteProperty) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Deopt(this: *mut Self, node: *mut Deopt) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_EnsureWritableFastElements(
        this: *mut Self,
        node: *mut EnsureWritableFastElements,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ExtendPropertiesBackingStore(
        this: *mut Self,
        node: *mut ExtendPropertiesBackingStore,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FastCreateClosure(this: *mut Self, node: *mut FastCreateClosure) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Abs(this: *mut Self, node: *mut Float64Abs) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Add(this: *mut Self, node: *mut Float64Add) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Compare(this: *mut Self, node: *mut Float64Compare) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Constant(this: *mut Self, node: *mut Float64Constant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64CountLeadingZeros(
        this: *mut Self,
        node: *mut Float64CountLeadingZeros,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Divide(this: *mut Self, node: *mut Float64Divide) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Exponentiate(this: *mut Self, node: *mut Float64Exponentiate) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Binary(this: *mut Self, node: *mut Float64Ieee754Binary) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Ieee754Unary(this: *mut Self, node: *mut Float64Ieee754Unary) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Max(this: *mut Self, node: *mut Float64Max) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Min(this: *mut Self, node: *mut Float64Min) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Modulus(this: *mut Self, node: *mut Float64Modulus) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Multiply(this: *mut Self, node: *mut Float64Multiply) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Negate(this: *mut Self, node: *mut Float64Negate) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Round(this: *mut Self, node: *mut Float64Round) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64RoundToFloat32(this: *mut Self, node: *mut Float64RoundToFloat32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64SameValue(this: *mut Self, node: *mut Float64SameValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64SpeculateSafeAdd(
        this: *mut Self,
        node: *mut Float64SpeculateSafeAdd,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Sqrt(this: *mut Self, node: *mut Float64Sqrt) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64Subtract(this: *mut Self, node: *mut Float64Subtract) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToBoolean(this: *mut Self, node: *mut Float64ToBoolean) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToSilencedFloat64(
        this: *mut Self,
        node: *mut Float64ToSilencedFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToString(this: *mut Self, node: *mut Float64ToString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToTagged(this: *mut Self, node: *mut Float64ToTagged) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Float64ToUint8Clamped(this: *mut Self, node: *mut Float64ToUint8Clamped) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInNext(this: *mut Self, node: *mut ForInNext) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ForInPrepare(this: *mut Self, node: *mut ForInPrepare) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FulfillPromise(this: *mut Self, node: *mut FulfillPromise) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_FunctionEntryStackCheck(
        this: *mut Self,
        node: *mut FunctionEntryStackCheck,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GapMove(this: *mut Self, node: *mut GapMove) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorRestoreRegister(
        this: *mut Self,
        node: *mut GeneratorRestoreRegister,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GeneratorStore(this: *mut Self, node: *mut GeneratorStore) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericAdd(this: *mut Self, node: *mut GenericAdd) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseAnd(this: *mut Self, node: *mut GenericBitwiseAnd) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseNot(this: *mut Self, node: *mut GenericBitwiseNot) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseOr(this: *mut Self, node: *mut GenericBitwiseOr) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericBitwiseXor(this: *mut Self, node: *mut GenericBitwiseXor) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDecrement(this: *mut Self, node: *mut GenericDecrement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericDivide(this: *mut Self, node: *mut GenericDivide) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericEqual(this: *mut Self, node: *mut GenericEqual) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericExponentiate(this: *mut Self, node: *mut GenericExponentiate) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThan(this: *mut Self, node: *mut GenericGreaterThan) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericGreaterThanOrEqual(
        this: *mut Self,
        node: *mut GenericGreaterThanOrEqual,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericIncrement(this: *mut Self, node: *mut GenericIncrement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThan(this: *mut Self, node: *mut GenericLessThan) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericLessThanOrEqual(this: *mut Self, node: *mut GenericLessThanOrEqual) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericModulus(this: *mut Self, node: *mut GenericModulus) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericMultiply(this: *mut Self, node: *mut GenericMultiply) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericNegate(this: *mut Self, node: *mut GenericNegate) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftLeft(this: *mut Self, node: *mut GenericShiftLeft) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRight(this: *mut Self, node: *mut GenericShiftRight) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericShiftRightLogical(
        this: *mut Self,
        node: *mut GenericShiftRightLogical,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericStrictEqual(this: *mut Self, node: *mut GenericStrictEqual) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GenericSubtract(this: *mut Self, node: *mut GenericSubtract) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_929f(this: *mut Self, node: *mut GetContinuationPreservedEmbedderData) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetIterator(this: *mut Self, node: *mut GetIterator) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetKeyedGeneric(this: *mut Self, node: *mut GetKeyedGeneric) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetSecondReturnedValue(this: *mut Self, node: *mut GetSecondReturnedValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_GetTemplateObject(this: *mut Self, node: *mut GetTemplateObject) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HandleNoHeapWritesInterrupt(
        this: *mut Self,
        node: *mut HandleNoHeapWritesInterrupt,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HasInPrototypeChain(this: *mut Self, node: *mut HasInPrototypeChain) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HeapConstant(this: *mut Self, node: *mut HeapConstant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64Constant(this: *mut Self, node: *mut HoleyFloat64Constant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64IsUndefinedOrHole(
        this: *mut Self,
        node: *mut HoleyFloat64IsUndefinedOrHole,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_HoleyFloat64ToTagged(this: *mut Self, node: *mut HoleyFloat64ToTagged) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Identity(this: *mut Self, node: *mut Identity) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InitialValue(this: *mut Self, node: *mut InitialValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_InlinedAllocation(this: *mut Self, node: *mut InlinedAllocation) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AbsWithOverflow(this: *mut Self, node: *mut Int32AbsWithOverflow) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Add(this: *mut Self, node: *mut Int32Add) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32AddWithOverflow(this: *mut Self, node: *mut Int32AddWithOverflow) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseAnd(this: *mut Self, node: *mut Int32BitwiseAnd) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseNot(this: *mut Self, node: *mut Int32BitwiseNot) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseOr(this: *mut Self, node: *mut Int32BitwiseOr) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32BitwiseXor(this: *mut Self, node: *mut Int32BitwiseXor) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Compare(this: *mut Self, node: *mut Int32Compare) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Constant(this: *mut Self, node: *mut Int32Constant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32CountLeadingZeros(this: *mut Self, node: *mut Int32CountLeadingZeros) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Decrement(this: *mut Self, node: *mut Int32Decrement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DecrementWithOverflow(
        this: *mut Self,
        node: *mut Int32DecrementWithOverflow,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Divide(this: *mut Self, node: *mut Int32Divide) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32DivideWithOverflow(
        this: *mut Self,
        node: *mut Int32DivideWithOverflow,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Increment(this: *mut Self, node: *mut Int32Increment) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32IncrementWithOverflow(
        this: *mut Self,
        node: *mut Int32IncrementWithOverflow,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ModulusWithOverflow(
        this: *mut Self,
        node: *mut Int32ModulusWithOverflow,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Multiply(this: *mut Self, node: *mut Int32Multiply) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyOverflownBits(
        this: *mut Self,
        node: *mut Int32MultiplyOverflownBits,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32MultiplyWithOverflow(
        this: *mut Self,
        node: *mut Int32MultiplyWithOverflow,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32NegateWithOverflow(
        this: *mut Self,
        node: *mut Int32NegateWithOverflow,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftLeft(this: *mut Self, node: *mut Int32ShiftLeft) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRight(this: *mut Self, node: *mut Int32ShiftRight) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ShiftRightLogical(this: *mut Self, node: *mut Int32ShiftRightLogical) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32Subtract(this: *mut Self, node: *mut Int32Subtract) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32SubtractWithOverflow(
        this: *mut Self,
        node: *mut Int32SubtractWithOverflow,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToBoolean(this: *mut Self, node: *mut Int32ToBoolean) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToNumber(this: *mut Self, node: *mut Int32ToNumber) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToString(this: *mut Self, node: *mut Int32ToString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Int32ToUint8Clamped(this: *mut Self, node: *mut Int32ToUint8Clamped) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrConstant(this: *mut Self, node: *mut IntPtrConstant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToBoolean(this: *mut Self, node: *mut IntPtrToBoolean) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_IntPtrToNumber(this: *mut Self, node: *mut IntPtrToNumber) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Jump(this: *mut Self, node: *mut Jump) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_JumpLoop(this: *mut Self, node: *mut JumpLoop) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlot(this: *mut Self, node: *mut LoadContextSlot) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadContextSlotNoCells(this: *mut Self, node: *mut LoadContextSlotNoCells) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewByteLength(this: *mut Self, node: *mut LoadDataViewByteLength) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDataViewDataPointer(
        this: *mut Self,
        node: *mut LoadDataViewDataPointer,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDictionaryField(this: *mut Self, node: *mut LoadDictionaryField) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_6c5a(this: *mut Self, node: *mut LoadDoubleConstantTypedArrayElement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleDataViewElement(
        this: *mut Self,
        node: *mut LoadDoubleDataViewElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut LoadDoubleTypedArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadEnumCacheLength(this: *mut Self, node: *mut LoadEnumCacheLength) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedArrayElement(this: *mut Self, node: *mut LoadFixedArrayElement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadFixedDoubleArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadFloat64(this: *mut Self, node: *mut LoadFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadGlobal(this: *mut Self, node: *mut LoadGlobal) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadHoleyFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut LoadHoleyFixedDoubleArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32(this: *mut Self, node: *mut LoadInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadInt32DataViewElement(
        this: *mut Self,
        node: *mut LoadInt32DataViewElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedFromSuperGeneric(
        this: *mut Self,
        node: *mut LoadNamedFromSuperGeneric,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadNamedGeneric(this: *mut Self, node: *mut LoadNamedGeneric) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_4a12(this: *mut Self, node: *mut LoadSignedIntConstantTypedArrayElement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadSignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadSignedIntTypedArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedField(this: *mut Self, node: *mut LoadTaggedField) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTaggedFieldByFieldIndex(
        this: *mut Self,
        node: *mut LoadTaggedFieldByFieldIndex,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadTypedArrayLength(this: *mut Self, node: *mut LoadTypedArrayLength) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUint32DataViewElement(
        this: *mut Self,
        node: *mut LoadUint32DataViewElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_6ba4(this: *mut Self, node: *mut LoadUnsignedIntConstantTypedArrayElement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LoadUnsignedIntTypedArrayElement(
        this: *mut Self,
        node: *mut LoadUnsignedIntTypedArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_LogicalNot(this: *mut Self, node: *mut LogicalNot) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MajorGCForCompilerTesting(
        this: *mut Self,
        node: *mut MajorGCForCompilerTesting,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGet(this: *mut Self, node: *mut MapPrototypeGet) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MapPrototypeGetInt32Key(
        this: *mut Self,
        node: *mut MapPrototypeGetInt32Key,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MaybeGrowFastElements(this: *mut Self, node: *mut MaybeGrowFastElements) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_MigrateMapIfNeeded(this: *mut Self, node: *mut MigrateMapIfNeeded) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NewConsString(this: *mut Self, node: *mut NewConsString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_NumberToString(this: *mut Self, node: *mut NumberToString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ObjectIsArray(this: *mut Self, node: *mut ObjectIsArray) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Phi(this: *mut Self, node: *mut Phi) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ProcessWasmArgument(this: *mut Self, node: *mut ProcessWasmArgument) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForLoop(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForLoop,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReduceInterruptBudgetForReturn(
        this: *mut Self,
        node: *mut ReduceInterruptBudgetForReturn,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RegisterInput(this: *mut Self, node: *mut RegisterInput) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RestLength(this: *mut Self, node: *mut RestLength) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Retain(this: *mut Self, node: *mut Retain) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Return(this: *mut Self, node: *mut Return) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ReturnedValue(this: *mut Self, node: *mut ReturnedValue) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_RootConstant(this: *mut Self, node: *mut RootConstant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_8d99(this: *mut Self, node: *mut SetContinuationPreservedEmbedderData) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetKeyedGeneric(this: *mut Self, node: *mut SetKeyedGeneric) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetNamedGeneric(this: *mut Self, node: *mut SetNamedGeneric) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPendingMessage(this: *mut Self, node: *mut SetPendingMessage) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SetPrototypeHas(this: *mut Self, node: *mut SetPrototypeHas) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SmiConstant(this: *mut Self, node: *mut SmiConstant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_SmiToString(this: *mut Self, node: *mut SmiToString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreContextSlotWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreContextSlotWithWriteBarrier,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_e037(this: *mut Self, node: *mut StoreDoubleConstantTypedArrayElement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleDataViewElement(
        this: *mut Self,
        node: *mut StoreDoubleDataViewElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreDoubleTypedArrayElement(
        this: *mut Self,
        node: *mut StoreDoubleTypedArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_550e(this: *mut Self, node: *mut StoreFixedArrayElementNoWriteBarrier) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_2411(this: *mut Self, node: *mut StoreFixedArrayElementWithWriteBarrier) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayElement(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFixedDoubleArrayHole(
        this: *mut Self,
        node: *mut StoreFixedDoubleArrayHole,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_09ee(this: *mut Self, node: *mut StoreFixedHoleyDoubleArrayElement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64(this: *mut Self, node: *mut StoreFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreFloat64ContextCell(
        this: *mut Self,
        node: *mut StoreFloat64ContextCell,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreGlobal(this: *mut Self, node: *mut StoreGlobal) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInArrayLiteralGeneric(
        this: *mut Self,
        node: *mut StoreInArrayLiteralGeneric,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32(this: *mut Self, node: *mut StoreInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32ContextCell(this: *mut Self, node: *mut StoreInt32ContextCell) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreInt32DataViewElement(
        this: *mut Self,
        node: *mut StoreInt32DataViewElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_cc76(this: *mut Self, node: *mut StoreIntConstantTypedArrayElement) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreIntTypedArrayElement(
        this: *mut Self,
        node: *mut StoreIntTypedArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreMap(this: *mut Self, node: *mut StoreMap) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreSmiContextCell(this: *mut Self, node: *mut StoreSmiContextCell) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldNoWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldNoWriteBarrier,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StoreTaggedFieldWithWriteBarrier(
        this: *mut Self,
        node: *mut StoreTaggedFieldWithWriteBarrier,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_852e(this: *mut Self, node: *mut StoreTrustedPointerFieldWithWriteBarrier) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringAt(this: *mut Self, node: *mut StringAt) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringConcat(this: *mut Self, node: *mut StringConcat) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringEqual(this: *mut Self, node: *mut StringEqual) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringIndexOf(this: *mut Self, node: *mut StringIndexOf) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLength(this: *mut Self, node: *mut StringLength) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringLocaleCompareIntl(
        this: *mut Self,
        node: *mut StringLocaleCompareIntl,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSlice(this: *mut Self, node: *mut StringSlice) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_StringSubstring(this: *mut Self, node: *mut StringSubstring) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Switch(this: *mut Self, node: *mut Switch) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedCountLeadingZeros(
        this: *mut Self,
        node: *mut TaggedCountLeadingZeros,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedEqual(this: *mut Self, node: *mut TaggedEqual) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedIndexConstant(this: *mut Self, node: *mut TaggedIndexConstant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TaggedNotEqual(this: *mut Self, node: *mut TaggedNotEqual) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestInstanceOf(this: *mut Self, node: *mut TestInstanceOf) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestTypeOf(this: *mut Self, node: *mut TestTypeOf) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TestUndetectable(this: *mut Self, node: *mut TestUndetectable) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Throw(this: *mut Self, node: *mut Throw) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotCallable(this: *mut Self, node: *mut ThrowIfNotCallable) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowIfNotSuperConstructor(
        this: *mut Self,
        node: *mut ThrowIfNotSuperConstructor,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowReferenceErrorIfTdzHole(
        this: *mut Self,
        node: *mut ThrowReferenceErrorIfTdzHole,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_0a11(this: *mut Self, node: *mut ThrowSuperAlreadyCalledIfNotTdzHole) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ThrowSuperNotCalledIfTdzHole(
        this: *mut Self,
        node: *mut ThrowSuperNotCalledIfTdzHole,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToBoolean(this: *mut Self, node: *mut ToBoolean) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToBooleanLogicalNot(this: *mut Self, node: *mut ToBooleanLogicalNot) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToName(this: *mut Self, node: *mut ToName) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToNumberOrNumeric(this: *mut Self, node: *mut ToNumberOrNumeric) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToObject(this: *mut Self, node: *mut ToObject) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ToString(this: *mut Self, node: *mut ToString) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionAndStoreArrayElement(
        this: *mut Self,
        node: *mut TransitionAndStoreArrayElement,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKind(this: *mut Self, node: *mut TransitionElementsKind) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TransitionElementsKindOrCheckMap(
        this: *mut Self,
        node: *mut TransitionElementsKindOrCheckMap,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Trap(this: *mut Self, node: *mut Trap) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_89d6(this: *mut Self, node: *mut TruncateCheckedNumberAsSafeIntToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_c31d(this: *mut Self, node: *mut TruncateCheckedNumberOrOddballToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64AsSafeIntToInt32(
        this: *mut Self,
        node: *mut TruncateFloat64AsSafeIntToInt32,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateFloat64ToInt32(this: *mut Self, node: *mut TruncateFloat64ToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_eeb1(this: *mut Self, node: *mut TruncateHoleyFloat64AsSafeIntToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut TruncateHoleyFloat64ToInt32,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TruncateUint32ToInt32(this: *mut Self, node: *mut TruncateUint32ToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_c5ee(this: *mut Self, node: *mut TruncateUnsafeNumberAsSafeIntToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_ef30(this: *mut Self, node: *mut TruncateUnsafeNumberOrOddballToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TrustedConstant(this: *mut Self, node: *mut TrustedConstant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_TurbofanStaticAssert(this: *mut Self, node: *mut TurbofanStaticAssert) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32Constant(this: *mut Self, node: *mut Uint32Constant) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToNumber(this: *mut Self, node: *mut Uint32ToNumber) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Uint32ToUint8Clamped(this: *mut Self, node: *mut Uint32ToUint8Clamped) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeFloat64ToHoleyFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeFloat64ToInt32(this: *mut Self, node: *mut UnsafeFloat64ToInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToFloat64(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeHoleyFloat64ToInt32(
        this: *mut Self,
        node: *mut UnsafeHoleyFloat64ToInt32,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeInt32ToUint32(this: *mut Self, node: *mut UnsafeInt32ToUint32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberOrOddballToFloat64(
        this: *mut Self,
        node: *mut UnsafeNumberOrOddballToFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_4768(this: *mut Self, node: *mut UnsafeNumberOrOddballToHoleyFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeNumberToFloat64(this: *mut Self, node: *mut UnsafeNumberToFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagFloat64(this: *mut Self, node: *mut UnsafeSmiTagFloat64) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagHoleyFloat64(
        this: *mut Self,
        node: *mut UnsafeSmiTagHoleyFloat64,
    ) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagInt32(this: *mut Self, node: *mut UnsafeSmiTagInt32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagIntPtr(this: *mut Self, node: *mut UnsafeSmiTagIntPtr) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiTagUint32(this: *mut Self, node: *mut UnsafeSmiTagUint32) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnsafeSmiUntag(this: *mut Self, node: *mut UnsafeSmiUntag) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UnwrapStringWrapper(this: *mut Self, node: *mut UnwrapStringWrapper) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_UpdateJSArrayLength(this: *mut Self, node: *mut UpdateJSArrayLength) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_VirtualObject(this: *mut Self, node: *mut VirtualObject) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_WeakMapPrototypeGet(this: *mut Self, node: *mut WeakMapPrototypeGet) -> ProcessResult {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).recorder_).log, {
                string::ctor_0(t_1.p(), c"Second::Process".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        process_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test {
    pub base: MaglevGraphProcessorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_vtable {
        destroy: MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphProcessorTest::ctor(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(TestWithNativeContext::isolate(this as *const TestWithNativeContext)));
        let script: *const i8 = c"\n    function f(a, b) { return a + b; }\n    %PrepareFunctionForOptimization(f);\n    f(1, 2);\n    (f)\n  ".as_ptr();
        let function = TestWithNativeContext::RunJS_JSFunction(this as *mut TestWithNativeContext, script);
        let mut info = MaglevCompilationInfo::New(
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
            function,
            BytecodeOffset::None_(),
        );
        let _info = rt::guard(&raw mut info);
        let graph = Graph::New(info.get());
        let mut persistent_scope = rt::room!(PersistentHandlesScope);
        PersistentHandlesScope::ctor(
            &raw mut persistent_scope,
            TestWithNativeContext::isolate(this as *const TestWithNativeContext),
        );
        let _persistent_scope = rt::guard(&raw mut persistent_scope);
        rt::large!(graph_builder, MaglevGraphBuilder);
        MaglevGraphBuilder::ctor(
            graph_builder,
            Isolate::AsLocalIsolate(TestWithNativeContext::isolate(this as *const TestWithNativeContext)),
            MaglevCompilationInfo::toplevel_compilation_unit(info.op_arrow()),
            graph,
            std::ptr::null_mut::<MaglevCallerDetails>(),
        );
        let _graph_builder = rt::guard(graph_builder);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevGraphBuilder::Build(graph_builder)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        145,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"graph_builder.Build()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut recorder = EventRecorder::new();
        let _recorder = rt::guard(&raw mut recorder);
        let mut processor = GraphBackwardProcessor_ad07::new_d26c(
            FirstBackwardProcessor::new(&raw mut recorder),
            SecondBackwardProcessor::new(&raw mut recorder),
        );
        GraphBackwardProcessor_ad07::ProcessGraph(&raw mut processor, graph);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(vector_string::__Cr_empty_const_18faa(
                    &raw const recorder.log,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        153,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"recorder.log.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_ade0e(
                &raw mut gtest_ar,
                c"recorder.log[0]".as_ptr(),
                c"\"First::PreProcessGraph\"".as_ptr(),
                vector_string::__Cr_op_index_usize_63c67(&raw mut recorder.log, 0),
                c"First::PreProcessGraph".as_ptr() as *const [i8; 23],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_ee57d(
                &raw mut gtest_ar,
                c"recorder.log[1]".as_ptr(),
                c"\"Second::PreProcessGraph\"".as_ptr(),
                vector_string::__Cr_op_index_usize_63c67(&raw mut recorder.log, 1),
                c"Second::PreProcessGraph".as_ptr() as *const [i8; 24],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_string_i8_array_i8_ptr_i8_ptr_string_ref_i8_array_ref_1415_314ca(
                &raw mut gtest_ar,
                c"recorder.log[recorder.log.size() - 2]".as_ptr(),
                c"\"Second::PostProcessGraph\"".as_ptr(),
                vector_string::__Cr_op_index_usize_63c67(
                    &raw mut recorder.log,
                    vector_string::__Cr_size_const_b1cb9(&raw const recorder.log).wrapping_sub(2),
                ),
                c"Second::PostProcessGraph".as_ptr() as *const [i8; 25],
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        &mut rt::scoped(PersistentHandlesScope::Detach(&raw mut persistent_scope)).0
            as *mut unique_ptr_PersistentHandles;
    }
}

pub static MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_test_info_() {
    *MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_594b_6594b);
        string::ctor_0(t_1.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GraphBackwardMultiProcessorOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    128,
                );
                t_2.live()
            },
            GetTypeId_MaglevGraphProcessorTest(),
            SuiteApiResolver_MaglevGraphProcessorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver_MaglevGraphProcessorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                128,
            ),
            __Cr_unique_ptr_594b_6594b::release({
                *t_4.p() = make_unique_45d5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphProcessorTest_GraphBackwardMultiProcessorOrder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphProcessorTest::dtor(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test {
    pub base: MaglevGraphProcessorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_vtable {
        destroy: MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphProcessorTest::ctor(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MaglevGraphProcessorTest::maglev_RunSubgraphTest_Lambda_Lambda_ref_26_18aaf(
            this as *mut MaglevGraphProcessorTest,
            &mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_TestBody_Lambda { this_: this },
        );
    }
}

pub static MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_test_info_() {
    *MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_705c);
        string::ctor_0(t_1.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoopHeaderAvailableExpressions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    162,
                );
                t_2.live()
            },
            GetTypeId_MaglevGraphProcessorTest(),
            SuiteApiResolver_MaglevGraphProcessorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver_MaglevGraphProcessorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                162,
            ),
            unique_ptr_705c::release({
                *t_4.p() = make_unique_643e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphProcessorTest::dtor(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_TestBody_Lambda {
    pub this_: *mut MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test,
}

impl MaglevGraphProcessorTest_LoopHeaderAvailableExpressions_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, reducer: *mut MaglevReducer_MaglevGraphOptimizer, block: *mut BasicBlock) {
        let object =
            MaglevReducer_MaglevGraphOptimizer::GetRootConstant(reducer, root_index::kUndefinedValue) as *mut ValueNode;
        let load = MaglevReducer_MaglevGraphOptimizer::AddNewNodeNoInputConversion_LoadDataViewByteLength(
            reducer,
            initializer_list_ValueNode_ptr {
                __begin_: &[object] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
        );
        let value: *mut ValueNode =
            &raw mut (*MaglevReducer_MaglevGraphOptimizer::GetFloat64Constant(reducer, 1.0)).base.base.base.base;
        let pure = MaglevReducer_MaglevGraphOptimizer::AddNewNodeNoInputConversion_Float64Add(
            reducer,
            initializer_list_ValueNode_ptr {
                __begin_: &[value, value] as *const [*mut ValueNode; 2] as *const *mut ValueNode,
                __size_: 2,
            },
        );
        let mut load_inputs = array_ValueNode_ptr_1 { __elems_: [object] };
        let mut pure_inputs = array_ValueNode_ptr_2 { __elems_: [value, value] };
        let mut backedge = KnownNodeAspects::New(Graph::kna_pool(MaglevReducer_MaglevGraphOptimizer::graph(reducer)));
        let _backedge = rt::guard(&raw mut backedge);
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list_bool { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for loop_has_effects in rt::values(range_1.begin(), range_1.end()) {
                {
                    let mut t_2 = rt::room!([bool; 2]);
                    *(&raw mut t_2 as *mut bool) = false;
                    *(&raw mut t_2 as *mut bool).add(1) = true;
                    let range_2 = initializer_list_bool { __begin_: &raw mut t_2 as *const bool, __size_: 2 };
                    for stale in rt::values(range_2.begin(), range_2.end()) {
                        let mut forward =
                            KnownNodeAspects::New(Graph::kna_pool(MaglevReducer_MaglevGraphOptimizer::graph(reducer)));
                        let _forward = rt::guard(&raw mut forward);
                        KnownNodeAspects::AddExpression_LoadDataViewByteLength(forward.op_arrow(), 1, load);
                        KnownNodeAspects::AddExpression_Float64Add(forward.op_arrow(), 2, pure);
                        if stale {
                            KnownNodeAspects::increment_effect_epoch(forward.op_arrow());
                        }
                        KnownNodeAspects::MergeForLoop(
                            forward.op_arrow(),
                            backedge.op_deref_KnownNodeAspects_ptr_0(),
                            TestWithNativeContextAndZone::zone((*this).this_ as *mut TestWithNativeContextAndZone),
                            std::ptr::null::<LoopEffects>(),
                            loop_has_effects,
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_1a8e(
                                &raw mut gtest_ar,
                                c"!loop_has_effects && !stale ? load : nullptr".as_ptr(),
                                c"forward->FindExpression<LoadDataViewByteLength>(1, load_inputs)".as_ptr(),
                                &if !loop_has_effects && !stale {
                                    load
                                } else {
                                    std::ptr::null_mut::<LoadDataViewByteLength>()
                                },
                                &KnownNodeAspects::FindExpression_LoadDataViewByteLength(
                                    forward.op_arrow(),
                                    1,
                                    &raw mut load_inputs,
                                ),
                            );
                            let _gtest_ar = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_3, Message);
                                    rt::temp!(t_5, AssertHelper);
                                    Message::ctor(t_3.p());
                                    let a_4 = t_3.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_5.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                                        185,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_5.live(), a_4);
                                }
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            EqHelper::Compare_Float64Add_ptr_Float64Add_ptr(
                                &raw mut gtest_ar,
                                c"pure".as_ptr(),
                                c"forward->FindExpression<Float64Add>(2, pure_inputs)".as_ptr(),
                                &raw const pure,
                                &KnownNodeAspects::FindExpression_Float64Add(
                                    forward.op_arrow(),
                                    2,
                                    &raw mut pure_inputs,
                                ),
                            );
                            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                            if !AssertionResult::to_bool(&raw const gtest_ar) {
                                {
                                    rt::temp!(t_6, Message);
                                    rt::temp!(t_8, AssertHelper);
                                    Message::ctor(t_6.p());
                                    let a_7 = t_6.live() as *const Message;
                                    AssertHelper::ctor(
                                        t_8.p(),
                                        TestPartResult::kNonFatalFailure,
                                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                                        186,
                                        AssertionResult::failure_message(&raw const gtest_ar),
                                    );
                                    AssertHelper::op_assign(t_8.live(), a_7);
                                }
                            }
                        }
                    }
                }
            }
        }
        MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock(reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test {
    pub base: MaglevGraphProcessorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_vtable {
        destroy: MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphProcessorTest::ctor(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MaglevGraphProcessorTest::maglev_RunSubgraphTest_Lambda_Lambda_ref_26_e4374(
            this as *mut MaglevGraphProcessorTest,
            &mut MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_TestBody_Lambda { _empty: 0 },
        );
    }
}

pub static MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_test_info_() {
    *MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ff0);
        string::ctor_0(t_1.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubgraphBufferStashingNodesFromBefore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            GetTypeId_MaglevGraphProcessorTest(),
            SuiteApiResolver_MaglevGraphProcessorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver_MaglevGraphProcessorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                193,
            ),
            unique_ptr_1ff0::release({
                *t_4.p() = make_unique_9f6a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphProcessorTest::dtor(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MaglevGraphProcessorTest_SubgraphBufferStashingNodesFromBefore_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, reducer: *mut MaglevReducer_MaglevGraphOptimizer, block: *mut BasicBlock) {
        MaglevReducer_MaglevGraphOptimizer::SetNewNodePosition(reducer, BasicBlockPosition::End());
        MaglevReducer_MaglevGraphOptimizer::AddNewNode_Float64Constant_f64(
            reducer,
            initializer_list_ValueNode_ptr::new(),
            &mut 1.0,
        );
        let original_nodes_size = internal_ZoneVector_Node_ptr_61005::size(BasicBlock::nodes(block));
        {
            // Top-level Subgraph directly instantiated in C++. Stashes buffered
            // nodes.
            rt::large!(top_sg, Subgraph_MaglevGraphOptimizer);
            Subgraph_MaglevGraphOptimizer::ctor(top_sg, reducer, 0);
            let _top_sg = rt::guard(top_sg);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"original_nodes_size".as_ptr(),
                    c"block->nodes().size()".as_ptr(),
                    &raw const original_nodes_size,
                    &internal_ZoneVector_Node_ptr_61005::size(BasicBlock::nodes(block)),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            205,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                // Nested Subgraph directly instantiated in C++.
                rt::large!(nested_sg, Subgraph_MaglevGraphOptimizer);
                Subgraph_MaglevGraphOptimizer::ctor(nested_sg, reducer, 0);
                let _nested_sg = rt::guard(nested_sg);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"original_nodes_size".as_ptr(),
                c"block->nodes().size()".as_ptr(),
                &raw const original_nodes_size,
                &internal_ZoneVector_Node_ptr_61005::size(BasicBlock::nodes(block)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock(reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test {
    pub base: MaglevGraphProcessorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_vtable {
        destroy: MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphProcessorTest::ctor(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MaglevGraphProcessorTest::maglev_RunSubgraphTest_Lambda_Lambda_ref_26_71cea(
            this as *mut MaglevGraphProcessorTest,
            &mut MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_TestBody_Lambda { _empty: 0 },
        );
    }
}

pub static MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_test_info_() {
    *MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c5a);
        string::ctor_0(t_1.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubgraphBufferStashingNestedParentAndChild".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    221,
                );
                t_2.live()
            },
            GetTypeId_MaglevGraphProcessorTest(),
            SuiteApiResolver_MaglevGraphProcessorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                221,
            ),
            SuiteApiResolver_MaglevGraphProcessorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                221,
            ),
            unique_ptr_1c5a::release({
                *t_4.p() = make_unique_9378();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphProcessorTest::dtor(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MaglevGraphProcessorTest_SubgraphBufferStashingNestedParentAndChild_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, reducer: *mut MaglevReducer_MaglevGraphOptimizer, block: *mut BasicBlock) {
        {
            rt::large!(parent_sg, Subgraph_MaglevGraphOptimizer);
            Subgraph_MaglevGraphOptimizer::ctor(parent_sg, reducer, 0);
            let _parent_sg = rt::guard(parent_sg);
            MaglevReducer_MaglevGraphOptimizer::AddNewNode_Float64Constant_f64(
                reducer,
                initializer_list_ValueNode_ptr::new(),
                &mut 2.0,
            );
            {
                rt::large!(child_sg, Subgraph_MaglevGraphOptimizer);
                Subgraph_MaglevGraphOptimizer::ctor(child_sg, reducer, 0);
                let _child_sg = rt::guard(child_sg);
                MaglevReducer_MaglevGraphOptimizer::AddNewNode_Float64Constant_f64(
                    reducer,
                    initializer_list_ValueNode_ptr::new(),
                    &mut 3.0,
                );
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevReducer_MaglevGraphOptimizer::HasPendingSplice(
                    reducer,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        235,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reducer.HasPendingSplice()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock(reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test {
    pub base: MaglevGraphProcessorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test),
    pub Setup: unsafe fn(
        *mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_vtable {
        destroy: MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphProcessorTest::ctor(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MaglevGraphProcessorTest::maglev_RunSubgraphTest_Lambda_Lambda_ref_26_20016(
            this as *mut MaglevGraphProcessorTest,
            &mut MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_TestBody_Lambda { _empty: 0 },
        );
    }
}

pub static MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_test_info_() {
    *MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f570);
        string::ctor_0(t_1.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubgraphEmptyTopLevelWithNestedNonEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    241,
                );
                t_2.live()
            },
            GetTypeId_MaglevGraphProcessorTest(),
            SuiteApiResolver_MaglevGraphProcessorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                241,
            ),
            SuiteApiResolver_MaglevGraphProcessorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                241,
            ),
            unique_ptr_f570::release({
                *t_4.p() = make_unique_ff58();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphProcessorTest::dtor(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MaglevGraphProcessorTest_SubgraphEmptyTopLevelWithNestedNonEmpty_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, reducer: *mut MaglevReducer_MaglevGraphOptimizer, block: *mut BasicBlock) {
        // Emit node before top_sg.
        MaglevReducer_MaglevGraphOptimizer::AddNewNode_Float64Constant_f64(
            reducer,
            initializer_list_ValueNode_ptr::new(),
            &mut 1.0,
        );
        let original_nodes_size = internal_ZoneVector_Node_ptr_61005::size(BasicBlock::nodes(block));
        {
            rt::large!(top_sg, Subgraph_MaglevGraphOptimizer);
            Subgraph_MaglevGraphOptimizer::ctor(top_sg, reducer, 0);
            let _top_sg = rt::guard(top_sg);
            {
                rt::large!(child_sg, Subgraph_MaglevGraphOptimizer);
                Subgraph_MaglevGraphOptimizer::ctor(child_sg, reducer, 0);
                let _child_sg = rt::guard(child_sg);
                MaglevReducer_MaglevGraphOptimizer::AddNewNode_Float64Constant_f64(
                    reducer,
                    initializer_list_ValueNode_ptr::new(),
                    &mut 4.0,
                );
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"original_nodes_size + 1".as_ptr(),
                c"block->nodes().size()".as_ptr(),
                &original_nodes_size.wrapping_add(1),
                &internal_ZoneVector_Node_ptr_61005::size(BasicBlock::nodes(block)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MaglevReducer_MaglevGraphOptimizer::HasPendingSplice(
                    reducer,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            __size_: 62,
                        },
                        260,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"reducer.HasPendingSplice()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock(reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphAbruptExit_Test {
    pub base: MaglevGraphProcessorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphAbruptExit_Test_vtable {
    pub destroy: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test),
    pub delete: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test),
    pub SetUp: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test),
    pub TearDown: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test),
    pub TestBody: unsafe fn(*mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test),
    pub Setup:
        unsafe fn(*mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MaglevGraphProcessorTest_SubgraphAbruptExit_Test_VTABLE: rt::Const<(
    rt::VTable<MaglevGraphProcessorTest_SubgraphAbruptExit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MaglevGraphProcessorTest_SubgraphAbruptExit_Test_vtable {
        destroy: MaglevGraphProcessorTest_SubgraphAbruptExit_Test::dtor,
        delete: |p0| unsafe {
            MaglevGraphProcessorTest_SubgraphAbruptExit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MaglevGraphProcessorTest_SubgraphAbruptExit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MaglevGraphProcessorTest_SubgraphAbruptExit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MaglevGraphProcessorTest::ctor(this as *mut MaglevGraphProcessorTest);
        *(this as *mut *const rt::Table) =
            &raw const MaglevGraphProcessorTest_SubgraphAbruptExit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        MaglevGraphProcessorTest::maglev_RunSubgraphTest_Lambda_Lambda_ref_26_a8008(
            this as *mut MaglevGraphProcessorTest,
            &mut MaglevGraphProcessorTest_SubgraphAbruptExit_Test_TestBody_Lambda { _empty: 0 },
        );
    }
}

pub static MaglevGraphProcessorTest_SubgraphAbruptExit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MaglevGraphProcessorTest_SubgraphAbruptExit_Test_test_info_() {
    *MaglevGraphProcessorTest_SubgraphAbruptExit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2088_22088);
        string::ctor_0(t_1.p(), c"MaglevGraphProcessorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubgraphAbruptExit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    266,
                );
                t_2.live()
            },
            GetTypeId_MaglevGraphProcessorTest(),
            SuiteApiResolver_MaglevGraphProcessorTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                266,
            ),
            SuiteApiResolver_MaglevGraphProcessorTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                266,
            ),
            __Cr_unique_ptr_2088_22088::release({
                *t_4.p() = make_unique_56c4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MaglevGraphProcessorTest_SubgraphAbruptExit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MaglevGraphProcessorTest::dtor(this as *mut MaglevGraphProcessorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphProcessorTest_SubgraphAbruptExit_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MaglevGraphProcessorTest_SubgraphAbruptExit_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, reducer: *mut MaglevReducer_MaglevGraphOptimizer, block: *mut BasicBlock) {
        {
            rt::large!(sg, Subgraph_MaglevGraphOptimizer);
            Subgraph_MaglevGraphOptimizer::ctor(sg, reducer, 0);
            let _sg = rt::guard(sg);
            MaglevReducer_MaglevGraphOptimizer::AddNewNode_Float64Constant_f64(
                reducer,
                initializer_list_ValueNode_ptr::new(),
                &mut 5.0,
            );
            // Abrupt exit path (e.g. Throw/Deopt) flushes nodes before setting
            // current_block to null.
            MaglevReducer_MaglevGraphOptimizer::FlushNodesToBlock(reducer);
            MaglevReducer_MaglevGraphOptimizer::set_current_block(reducer, std::ptr::null_mut::<BasicBlock>());
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_BasicBlock_ptr_BasicBlock_ptr_i8_ptr_i8_ptr_BasicBlock_ptr_ref_BasicBlock_ptr_8b286(&raw mut gtest_ar, c"block".as_ptr(), c"reducer.current_block()".as_ptr(), &raw const block, &MaglevReducer_MaglevGraphOptimizer::current_block(reducer));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/maglev/maglev-graph-processor-unittest.cc".as_ptr(),
                        279,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}
