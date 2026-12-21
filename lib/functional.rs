// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/bind_front.h, third_party/libc++/src/include/__functional/function.h, third_party/libc++/src/include/__functional/hash.h, third_party/libc++/src/include/__functional/identity.h, third_party/libc++/src/include/__functional/invoke.h, third_party/libc++/src/include/__functional/operations.h, third_party/libc++/src/include/__functional/perfect_forward.h, third_party/libc++/src/include/__functional/ranges_operations.h

use crate::imports::{__hash_memory, __libcpp_verbose_abort_2};
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_platform::JobDelegate;
use crate::lib::{algorithm, type_traits, utility};
use crate::lib::algorithm::{CallWithValueRarityStateEntry, InvokeGetArgumentValuesAsTupleClosure, InvokeHashEqHash};
use crate::lib::exception::exception;
use crate::lib::hash_table::CallWithValue;
use crate::lib::memory::{allocator, shared_ptr};
use crate::lib::ostream::ostream;
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::string_view::{basic_string_view, string_view, u16string_view};
use crate::lib::tuple::{
    TupleI32I32U8, TupleI32I32U8Allocator, TupleMember, TupleStringBasicStringFlagsU16, TupleStringBasicStringFlagsU8,
    get_mut_ptr_0_member, get_mut_ptr_1_member, tuple_1_2, tuple_3,
};
use crate::lib::type_traits::{
    CallWith4Args, CallWithArgsAndArgs, CallWithI32AndValue, InvokeFindOrderedHashTableEntryForSmiKeyClosure, InvokeFn,
    InvokeHashNodeClosure, InvokeRunSelftestClosure, InvokeTestBodyClosure, InvokeTryEmitInlineSmiCompareClosure,
    __invoke_closure_8, __invoke_fn_function, __invoke_ptr_2, __invoke_r, __invoke_r_2, __invoke_r_3, __invoke_r_4,
    __invoke_r_5, __invoke_r_ref, __invoke_r_string, __invoke_r_void, __invoke_r_void_3, __invoke_r_void_ref,
    __invoke_void_return_wrapper, false_type,
};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::{CallWithValueMoveKey, pair, swap_mut};
use crate::lib::vector::vector;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::{logging, small_map};
use crate::src::base::flags::Flags;
use crate::src::base::logging::EqWithValue;
use crate::src::base::once::CallOnceClosure;
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::src::base::thread_id::ThreadId;
use crate::src::common::globals::{
    BranchHint, ConvertReceiverMode, CreateArgumentsType, IsStaticFlag, SilenceNanMode, WasmCodePointer,
};
use crate::src::compiler::operator;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    ActionIgnoreArgs, Eq_2, ReturnActionImpl, StdFunctionAdaptor,
};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::ThreadRunnerBase;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
#[cfg(feature = "builtins")]
use crate::lib::type_traits::{
    InvokeAllocateConsStringClosure, InvokeGenerateAsyncFromSyncIteratorMethodClosure_2,
    InvokeGenerateGetPropertyImplClosure, InvokeGenerateObjectToStringImplClosure, InvokeRunPromiseHookClosure,
    __invoke_r_code_assembler_label, __invoke_r_map, __invoke_r_object, __invoke_r_t_node, __invoke_r_t_node_2,
    __invoke_r_t_node_3,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_array_gen::{
    ArrayBuiltinsAssembler, CloneElementsOfFixedArrayClosure, GenerateArrayPrototypePushImplClosure,
    GenerateCreateObjectFromSlowBoilerplateHelperImplClosure,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_async_generator_gen::GenerateAsyncGeneratorReturnImplClosure;
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_async_iterator_gen::{
    AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure,
    AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2,
    AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3,
    GenerateAsyncFromSyncIteratorPrototypeNextImplClosure, GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure,
    GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_call_gen::CallReceiverClosure;
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_collections_gen::{
    AddConstructorEntriesFromSetClosure, BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure,
    BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2, FindKeyIndexForInsertionClosure,
    FindKeyIndexForKeyClosure, FindOrderedHashTableEntryForBigIntKeyClosure,
    FindOrderedHashTableEntryForHeapNumberKeyClosure, FindOrderedHashTableEntryForOtherKeyClosure,
    FindOrderedHashTableEntryForSmiKeyClosure, FindOrderedHashTableEntryForStringKeyClosure,
    GenerateWeakCollectionSetImplClosure, GenerateWeakMapPrototypeGetOrInsertImplClosure,
    LoadAndNormalizeFixedArrayElementClosure, TransitionAndUpdateClosure,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_constructor_gen::{
    GenerateConstructBaselineImplClosure, GenerateConstructForwardAllArgsBaselineImplClosure,
    GenerateConstructForwardAllArgsWithFeedbackImplClosure, GenerateConstructWithFeedbackImplClosure,
    GenerateConstructWithSpreadBaselineImplClosure, GenerateConstructWithSpreadWithFeedbackImplClosure,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_internal_gen::{
    GetPropertyAssemblerGenerateGetPropertyImplClosure, GetPropertyAssemblerGenerateGetPropertyImplClosure_2,
    GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure,
    GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2,
    SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure,
    SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_intl_gen::{
    GenerateStringToLowerCaseIntlImplClosure, GenerateWasmStringToLowerCaseIntlImplClosure,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_microtask_queue_gen::RunPromiseHookClosure;
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_number_gen::{
    GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure,
    GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure,
    GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure,
    GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure,
    GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure,
    GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_object_gen::{
    GenerateObjectAssignImplClosure, ObjectToStringAssemblerGenerateObjectToStringImplClosure,
    ObjectToStringAssemblerGenerateObjectToStringImplClosure_2,
    ObjectToStringAssemblerGenerateObjectToStringImplClosure_3,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_regexp_gen::{
    ConstructNewResultFromMatchInfoClosure, FlatSubject, RegExpBuiltinsAssemblerMatches,
    RegExpBuiltinsAssemblerRegExpInitializeClosure, RegExpBuiltinsAssemblerRegExpInitializeClosure_2,
    RegExpBuiltinsAssemblerRegExpInitializeClosure_3, RegExpBuiltinsAssemblerRegExpInitializeClosure_4,
    RegExpMatchGlobalClosure, ReplaceMatchesClosure,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_string_gen::{
    AllocAndCopyStringCharactersClosure, AllocateConsStringClosure, AllocateConsStringClosure_2,
    CopyStringCharactersClosure, GenerateStringPrototypeMatchAllImplClosure, GenerateStringPrototypeReplaceImplClosure,
    GenerateStringPrototypeSplitImplClosure, StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure,
    StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::lib::functional;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::lib::functional::{
    CREATE_POLICY_ADD_CONSTRUCTOR_ENTRIES_FROM_FAST_JS_ARRAY_CLOSURE,
    CREATE_POLICY_ADD_CONSTRUCTOR_ENTRIES_FROM_FAST_JS_ARRAY_CLOSURE_2,
    CREATE_POLICY_ADD_CONSTRUCTOR_ENTRIES_FROM_SET_CLOSURE, CREATE_POLICY_ALLOC_AND_COPY_STRING_CHARACTERS_CLOSURE,
    CREATE_POLICY_ALLOC_AND_COPY_STRING_CHARACTERS_CLOSURE_2, CREATE_POLICY_BUILD_APPEND_JS_ARRAY_CLOSURE,
    CREATE_POLICY_CALL_RECEIVER_CLOSURE, CREATE_POLICY_CALL_RECEIVER_CLOSURE_2, CREATE_POLICY_CHECK_CLOSURE,
    CREATE_POLICY_CLONE_ELEMENTS_OF_FIXED_ARRAY_CLOSURE, CREATE_POLICY_CONSTRUCT_NEW_RESULT_FROM_MATCH_INFO_CLOSURE,
    CREATE_POLICY_COPY_RANGE_CLOSURE, CREATE_POLICY_COPY_RANGE_CLOSURE_2, CREATE_POLICY_COPY_STRING_CHARACTERS_CLOSURE,
    CREATE_POLICY_COPY_STRING_CHARACTERS_CLOSURE_2, CREATE_POLICY_EXIT_POINT_CLOSURE,
    CREATE_POLICY_EXTRACT_TO_FIXED_ARRAY_CLOSURE, CREATE_POLICY_EXTRACT_TO_FIXED_ARRAY_CLOSURE_2,
    CREATE_POLICY_FAST_CLONE_JS_OBJECT_CLOSURE, CREATE_POLICY_FILL_FIXED_ARRAY_WITH_VALUE_CLOSURE,
    CREATE_POLICY_FILL_FIXED_ARRAY_WITH_VALUE_CLOSURE_2, CREATE_POLICY_FIND_KEY_INDEX_FOR_KEY_CLOSURE,
    CREATE_POLICY_GENERATE_ARRAY_PROTOTYPE_PUSH_IMPL_CLOSURE,
    CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_METHOD_CLOSURE,
    CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_METHOD_CLOSURE_2,
    CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_PROTOTYPE_RETURN_IMPL_CLOSURE,
    CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_PROTOTYPE_THROW_IMPL_CLOSURE,
    CREATE_POLICY_GENERATE_ASYNC_GENERATOR_RETURN_IMPL_CLOSURE, CREATE_POLICY_GENERATE_CLONE_OBJECT_IC_SLOW_CLOSURE,
    CREATE_POLICY_GENERATE_CREATE_OBJECT_FROM_SLOW_BOILERPLATE_HELPER_IMPL_CLOSURE,
    CREATE_POLICY_GENERATE_OBJECT_ASSIGN_IMPL_CLOSURE, CREATE_POLICY_GENERATE_STRING_FROM_CHAR_CODE_IMPL_CLOSURE,
    CREATE_POLICY_GENERATE_STRING_FROM_CHAR_CODE_IMPL_CLOSURE_2,
    CREATE_POLICY_GENERATE_STRING_PROTOTYPE_MATCH_ALL_IMPL_CLOSURE,
    CREATE_POLICY_GENERATE_STRING_PROTOTYPE_REPLACE_IMPL_CLOSURE,
    CREATE_POLICY_GENERATE_STRING_PROTOTYPE_SPLIT_IMPL_CLOSURE, CREATE_POLICY_HANDLE_STORE_IC_PROTO_HANDLER_CLOSURE,
    CREATE_POLICY_HAS_PROPERTY_CLOSURE, CREATE_POLICY_LOOKUP_LINEAR_CLOSURE, CREATE_POLICY_LOOKUP_LINEAR_CLOSURE_2,
    CREATE_POLICY_MAKE_VECTOR_SLOT_FEEDBACK_UPDATER_CLOSURE, CREATE_POLICY_REGEXP_INITIALIZE_CLOSURE,
    CREATE_POLICY_REGEXP_INITIALIZE_CLOSURE_2, CREATE_POLICY_REGEXP_MATCH_GLOBAL_CLOSURE,
    CREATE_POLICY_REPLACE_MATCHES_CLOSURE, CREATE_POLICY_SET_OR_COPY_DATA_PROPERTIES_CLOSURE,
    CREATE_POLICY_SET_OR_COPY_DATA_PROPERTIES_CLOSURE_2, CREATE_POLICY_TO_LENGTH_INLINE_CLOSURE,
    CREATE_POLICY_TO_LENGTH_INLINE_CLOSURE_2, CREATE_POLICY_TO_NUMBER_INLINE_CLOSURE,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::codegen::code_stub_assembler::{CopyRangeClosureObject, CopyRangeClosureSmi};
#[cfg(feature = "builtins")]
use crate::src::builtins::setup_builtins_internal::SetupBuiltinsInternalClosure;
#[cfg(feature = "builtins")]
use crate::src::codegen::code_stub_assembler::{
    BuildAppendJSArrayClosure, BuildFastArrayForEachClosure, CallIteratorNextClosure, CheckClosure, CodeStubAssembler,
    CodeStubAssemblerFillFixedArrayWithValueClosure, CodeStubAssemblerFillFixedArrayWithValueClosure_2,
    CodeStubAssemblerFillFixedArrayWithValueClosure_3, CodeStubAssemblerFillFixedArrayWithValueClosure_4,
    CodeStubAssemblerGetFunctionContextSlotInitialValueClosure,
    CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2, CodeStubAssemblerHasPropertyClosure,
    CodeStubAssemblerHasPropertyClosure_2, CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure,
    CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2, CodeStubAssemblerLoadFastPropertiesClosure,
    CodeStubAssemblerLoadFastPropertiesClosure_2, CodeStubAssemblerLoadMapBackPointerClosure_2,
    CodeStubAssemblerToLengthInlineClosure, CodeStubAssemblerToLengthInlineClosure_2,
    CodeStubAssemblerToNumberInlineClosure, CodeStubAssemblerToNumberInlineClosure_2, CopyToFixedArrayWithHolesClosure,
    ExtractToFixedArrayClosure, FastCloneJSObjectClosure, ForOfNextHelperClosure,
    GenerateBinaryOpAndTryPatchCodeClosure, GenerateUnaryOpAndTryPatchCodeClosure, GetResultValueForHoleClosure,
    LookupLinearClosure, MetaTableAccessor, MoveElementsClosure,
};
#[cfg(feature = "builtins")]
use crate::src::codegen::turboshaft_builtins_assembler::TaggedToWord32OrBigIntImplClosure;
#[cfg(feature = "builtins")]
use crate::src::ic::accessor_assembler::{
    AccessorAssemblerLazyLoadICParametersClosure, AccessorAssemblerLazyLoadICParametersClosure_2,
    AccessorAssemblerLazyLoadICParametersClosure_3, ExitPointClosure, GenerateCloneObjectICSlowClosure,
    HandleLoadFieldClosure, HandleStoreFieldAndReturnClosure, HandleStoreICProtoHandlerClosure, LoadICFieldClosure,
    StoreICFrequentHandlerClosure,
};
#[cfg(feature = "builtins")]
use crate::src::ic::binary_op_assembler::{
    BinaryOpAssemblerGenerateDivideWithFeedbackClosure, BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2,
    BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure,
    BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2, BinaryOpAssemblerGenerateModulusWithFeedbackClosure,
    BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2, BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure,
    BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2, BinaryOpAssemblerGenerateSubtractWithFeedbackClosure,
    BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2, MakeVectorSlotFeedbackUpdaterClosure,
};
#[cfg(feature = "builtins")]
use crate::src::ic::unary_op_assembler::{
    NegateClosure, UnaryOpAssemblerImplIncrementOrDecrementClosure, UnaryOpAssemblerImplIncrementOrDecrementClosure_2,
    UnaryOpAssemblerImplIncrementOrDecrementClosure_3,
};
#[cfg(feature = "builtins")]
use crate::src::interpreter::interpreter_assembler::CallJSWithSpreadAndDispatchClosure;
#[cfg(feature = "builtins")]
use crate::src::interpreter::interpreter_generator::{BinaryOpWithFeedbackWithoutDispatchClosure, GenerateImplClosure};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper;
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::test_code_stub_assembler::CallFunctionWithStackPointerChecksClosure;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_code_stub_assembler::TestArgumentsForEachClosure;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::{Closure_2, RegexParser};
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::minimize_command::{RunClosure, RunClosure_2, RunClosure_3, RunClosure_4};
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::selftest_command::RunSelftestClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::shell_command::{
    ShellReduceClosure, ShellReduceClosure_2, ShellReduceClosure_3, ShellReduceClosure_4,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::functional::{
    CREATE_POLICY_FUZZ_ONE_CLOSURE, CREATE_POLICY_PICK_RELATED_CLOSURE, CREATE_POLICY_PICK_RELATED_CLOSURE_2,
    CREATE_POLICY_PICK_RELATED_CLOSURE_3, CREATE_POLICY_PICK_RELATED_CLOSURE_4, CREATE_POLICY_REDUCE_CLOSURE,
    CREATE_POLICY_REDUCE_CLOSURE_2, CREATE_POLICY_REDUCE_CLOSURE_3, CREATE_POLICY_RUN_CLOSURE,
    CREATE_POLICY_RUN_CLOSURE_2, CREATE_POLICY_RUN_CLOSURE_3,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::Program;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::PickRelatedClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::RarityStateEntry;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::{FuzzOneClosure, ProcessCrashClosure, StartClosure};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Expression, Statement};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Scope;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::codegen::CodeGen;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::{GenContext, Generator};
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutator::Mutator;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutators::PickGeneratorClosure;
#[cfg(feature = "testing")]
use crate::test_::common::copies::lib::functional::{
    CREATE_POLICY_CONNECT_SESSION_CLOSURE, CREATE_POLICY_CREATE_CONTEXT_CLOSURE,
};
#[cfg(feature = "testing")]
use crate::test_::inspector::inspector_test::{ConnectSessionClosure, CreateContextClosure};
#[cfg(feature = "testing")]
use crate::test_::inspector::isolate_data::InspectorIsolateData;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{ActionAdaptor, ActionAdaptor_2};
#[cfg(feature = "tests")]
use crate::test_::common::code_assembler_tester::{
    CodeAssemblerTesterClosure, CodeAssemblerTesterClosure_2, CodeAssemblerTesterClosure_3,
    CodeAssemblerTesterClosure_4, CodeAssemblerTesterClosure_5, CodeAssemblerTesterClosure_6,
    CodeAssemblerTesterClosure_7, CodeAssemblerTesterClosure_8, CodeAssemblerTesterClosure_9,
};
#[cfg(feature = "torque_base")]
use crate::imports::{bad_function_call_vtable, dispose_38};
#[cfg(feature = "torque_base")]
use crate::lib::vector::TypeVector;
#[cfg(feature = "torque_base")]
use crate::src::torque::ast;
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::builtin::VOID_TYPE_INFO;
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::lib::functional::{
    CREATE_POLICY_FN, CREATE_POLICY_GENERATE_ARRAY_LENGTH_CLOSURE,
    CREATE_POLICY_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE,
    CREATE_POLICY_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_2,
    CREATE_POLICY_GENERATE_MACRO_FUNCTION_DECLARATION_CLOSURE, CREATE_POLICY_VISIT_CLOSURE,
    CREATE_POLICY_WRITE_FIELD_OFFSET_GETTER_CLOSURE,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::earley_parser::Item;
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::CppInclude;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{
    GenerateArrayLengthClosure, GenerateMacroFunctionDeclarationClosure,
    ImplementationVisitorGenerateExportedMacrosAssemblerClosure,
    ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2, LocationReference, VisitClosure,
    WriteFieldOffsetGetterClosure,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::instructions::DefinitionLocation;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json::JsonValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::SourceId;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::{BuiltinPointerType, UnionType};
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::json::value;
#[cfg(feature = "unittests")]
use crate::lib::map::MapValueString;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleSimd128ArraySimd128, TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::VariantNumType;
#[cfg(feature = "unittests")]
use crate::lib::vector::{
    VectorDriverActionSpec, VectorEdgeSpec, VectorFieldType, VectorFunctionType, VectorFuzzBinopOp, VectorGenericKind,
    VectorModuleVector, VectorRecursionGroup, VectorSimd128_2, VectorSimd128_3, VectorSimd128_4,
    VectorSourceModuleSpec, VectorStmtSpec, VectorStringPairValue, VectorSubType, VectorSyntheticModuleKind,
    VectorValType, VectorValueVector, VectorWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceMachineLoweringReducer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::api::api_wasm_unittest::WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::api::gc_callbacks_unittest::{
    GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure,
    GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::sloppy_equality_unittest::{
    JSEqualClosure, SpeculativeNumberEqualClosure, TestSloppyEqualityFactoryOperatorChangeClosure,
    TestSloppyEqualityFactoryOperatorChangeClosure_2,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance,
    LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance,
    LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance,
    LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::functional::{
    CREATE_POLICY_ACTION_ADAPTOR, CREATE_POLICY_ACTION_ADAPTOR_2, CREATE_POLICY_ACTION_ADAPTOR_3,
    CREATE_POLICY_ACTION_ADAPTOR_4, CREATE_POLICY_ACTION_ADAPTOR_5, CREATE_POLICY_ACTION_ADAPTOR_6,
    CREATE_POLICY_ACTION_ADAPTOR_7, CREATE_POLICY_ACTION_ADAPTOR_8, CREATE_POLICY_CREATE_SUBSTRING_CLOSURE,
    CREATE_POLICY_CREATE_SUBSTRING_CLOSURE_2, CREATE_POLICY_LOGICAL_ANY_CLOSURE, CREATE_POLICY_LOGICAL_ANY_CLOSURE_2,
    CREATE_POLICY_REDUCE_DOUBLE_ARRAY_MIN_MAX_CLOSURE, CREATE_POLICY_REDUCE_NEW_ARRAY_CLOSURE, CREATE_POLICY_REDUCTION,
    CREATE_POLICY_SHARED_ARRAY_BUFFER, CREATE_POLICY_TEST_BODY_CLOSURE, CREATE_POLICY_TEST_BODY_CLOSURE_10,
    CREATE_POLICY_TEST_BODY_CLOSURE_11, CREATE_POLICY_TEST_BODY_CLOSURE_12, CREATE_POLICY_TEST_BODY_CLOSURE_13,
    CREATE_POLICY_TEST_BODY_CLOSURE_14, CREATE_POLICY_TEST_BODY_CLOSURE_15, CREATE_POLICY_TEST_BODY_CLOSURE_16,
    CREATE_POLICY_TEST_BODY_CLOSURE_17, CREATE_POLICY_TEST_BODY_CLOSURE_18, CREATE_POLICY_TEST_BODY_CLOSURE_19,
    CREATE_POLICY_TEST_BODY_CLOSURE_2, CREATE_POLICY_TEST_BODY_CLOSURE_20, CREATE_POLICY_TEST_BODY_CLOSURE_3,
    CREATE_POLICY_TEST_BODY_CLOSURE_4, CREATE_POLICY_TEST_BODY_CLOSURE_5, CREATE_POLICY_TEST_BODY_CLOSURE_6,
    CREATE_POLICY_TEST_BODY_CLOSURE_7, CREATE_POLICY_TEST_BODY_CLOSURE_8, CREATE_POLICY_TEST_BODY_CLOSURE_9,
    CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR, CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_10,
    CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_11, CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_12,
    CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_13, CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_14,
    CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_2, CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_3,
    CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_4, CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_5,
    CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_6, CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_7,
    CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_8, CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_9,
    CREATE_POLICY_TS_SIMD256_VERIFY_SCOPE_CLOSURE, CREATE_POLICY_U32_IMPL, CREATE_POLICY_U32_ONCE_IMPL,
    CREATE_POLICY_USIZE_IMPL, CREATE_POLICY_USIZE_ONCE_IMPL,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleI32Set, TupleI32VectorI32, TupleModule, TupleModuleGraphSpec, TupleStringBasicStringI8,
    TupleStringBasicStringString, TupleWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::codegen::code_stub_assembler::{
    LogicalAnyClosure, LogicalAnyClosureBoolT, LogicalAnyClosureTestBodyClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerMachineLoweringReducer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::{
    MicrotaskQueueTestBufferGrowthTestTestBodyClosure, MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2,
    MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3, MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure,
    MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure, MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure,
    MicrotaskQueueTestVisitRootTestTestBodyClosure, MicrotaskQueueTestVisitRootTestTestBodyClosure_2,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::{
    CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure,
    CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure,
    CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::libplatform::default_worker_threads_task_runner_unittest::{
    DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2,
    DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2,
    DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2,
    DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3,
    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2,
    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3,
    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2,
    DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2,
    DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3,
    DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure,
    DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2, PostingThreadRunClosure,
    SetTimeAndWakeUpRunnerClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::libsampler::signals_and_mutexes_unittest::{
    SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure, SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_csa_unittest::CSATestRunner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_infra::TestSequence;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_shared_tests::{
    SharedSwissTableTestsTestEmptyClosure, SharedSwissTableTestsTestEmptyClosure_2,
    SharedSwissTableTestsTestEmptyClosure_3, SharedSwissTableTestsTestEmptyClosure_4,
    SharedSwissTableTestsTestEmptyClosure_5, TestAddAtBoundariesClosure, TestAllocationClosure,
    TestAtFullCapacityClosure, TestBeyondInitialGroupClosure, TestDeleteAtBoundariesClosure,
    TestOverwritePresentAtBoundariesClosure, TestReAddSameKeyClosure, TestRehashInplaceClosure, TestResize1Closure,
    TestResize2Closure, TestSameH2Closure, TestShrinkClosure, TestShrinkOnDeleteClosure, TestShrinkToInitialClosure,
    TestSimpleAddClosure, TestSimpleDeleteClosure, TestSimpleUpdateClosure, TestUpdateAtBoundariesClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_unittest::RuntimeTestRunner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::value_serializer_unittest::{
    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectClosure, ValueSerializerTestWithHostObjectClosure_2,
    ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2,
    ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure,
    ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
#[cfg(feature = "unittests")]
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryFlagsClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::torque::ls_message_unittest::{
    LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure,
    LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure,
    LanguageServerMessageGotoDefinitionTestTestBodyClosure, LanguageServerMessageGotoDefinitionTestTestBodyClosure_2,
    LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure,
    LanguageServerMessageInitializeRequestTestTestBodyClosure,
    LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure,
    LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure,
    LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::compilation_cache_unittest::TestModuleSharingBetweenIsolatesClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_simd_unittest::{
    RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure, ShuffleKey,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_unittest::{
    RunWasmI32DivUOnDifferentRegistersClosure, RunWasmI32RemUOnDifferentRegistersClosure,
    RunWasmI32ShrUOnDifferentRegistersClosure, RunWasmI64DivUOnDifferentRegistersClosure,
    RunWasmI64RemUOnDifferentRegistersClosure, RunWasmI64ShrUOnDifferentRegistersClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    Closure, FuzzBinopOp, FuzzExtMulPairwiseTree,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_compilation_unittest::{
    RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure,
    RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::{
    NewIsolateScope, WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure,
    WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2,
    WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure,
    WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::wasm_simd_utils::TSSimd256VerifyScopeClosure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::ConfigurationClosure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::GTestTestAdaptorTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::ActionIgnoreArgsSharedArrayBuffer;
#[cfg(feature = "v8")]
use crate::builtin_definitions::builtin;
#[cfg(feature = "v8")]
use crate::include::v8_isolate;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::MaybeLocal;
#[cfg(feature = "v8")]
use crate::include::v8_snapshot::StartupData;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::include::v8_wasm::{CompiledWasmModule, ModuleCachingInterface};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::FormattedValue;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::OwnedRelativeTo;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::TemporalError;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{ResultDuration,
ResultInstant, ResultParsedDate, ResultParsedDateTime, ResultParsedZonedDateTime, ResultPlainTime, result};
#[cfg(feature = "v8")]
use crate::lib::type_traits::{__invoke_r_fn, __invoke_r_str};
#[cfg(feature = "v8")]
use crate::lib::variant::{VariantWasmModuleObject, monostate};
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::JSDispatchHandle;
#[cfg(feature = "v8")]
use crate::src::baseline::baseline_compiler::{TryEmitInlineSmiCompareClosure, TryEmitInlineSmiCompareClosure_2};
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::external_reference::ExternalReference;
#[cfg(feature = "v8")]
use crate::src::codegen::label::{Label, LabelDistance};
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
#[cfg(feature = "v8")]
use crate::src::codegen::signature::FunctionSig;
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::{TNode, UintPtrT, Word32T};
#[cfg(feature = "v8")]
use crate::src::common::operation::Operation;
#[cfg(feature = "v8")]
use crate::src::compiler::turbofan_types;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::RpoNumber;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::move_optimizer::MoveKey;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::TopLevelLiveRange;
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::CodeAssemblerState;
#[cfg(feature = "v8")]
use crate::src::compiler::common_operator::{
    AssertParameters, BranchParameters, DeoptimizeParameters, ExitMachineGraphParameters, IfValueParameters,
    LoadTrustedPointerParameters, ObjectStateInfo, ParameterInfo, RegionObservability, RelocatablePtrConstantInfo,
    SLVerifierHintParameters, SelectParameters, SparseInputMask, TypedObjectStateInfo, TypedStateValueInfo,
};
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::{EffectGraphReducerReduction, EscapeAnalysisClosure, Variable};
#[cfg(feature = "v8")]
use crate::src::compiler::feedback_source::FeedbackSource;
#[cfg(feature = "v8")]
use crate::src::compiler::frame_states::FrameStateInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::globals::{CheckForMinusZeroMode, StackCheckKind};
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{HeapObjectRef, JSFunctionRef, MapRef, ScopeInfoRef, SharedFunctionInfoRef};
#[cfg(feature = "v8")]
use crate::src::compiler::js_call_reducer::{
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4, JSCallReducerAssemblerClosure,
    JSCallReducerAssemblerFor1ZeroUntilClosure, JSCallReducerAssemblerFor1ZeroUntilClosure_2,
    JSCallReducerAssemblerForZeroUntilClosure, JSCallReducerAssemblerForZeroUntilClosure_2,
    ReduceArrayPrototypeIndexOfIncludesClosure, ReduceStringPrototypeSliceClosure,
    ReduceStringPrototypeSubstringClosure,
};
#[cfg(feature = "v8")]
use crate::src::compiler::js_native_context_specialization::{
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
};
#[cfg(feature = "v8")]
use crate::src::compiler::js_operator::{
    CallForwardVarargsParameters, CallParameters, CallRuntimeParameters, CloneObjectParameters,
    ConstructForwardVarargsParameters, ConstructParameters, ContextAccess, CreateArrayIteratorParameters,
    CreateArrayParameters, CreateBoundFunctionParameters, CreateCollectionIteratorParameters,
    CreateFunctionContextParameters, CreateGeneratorObjectParameters, CreateLiteralParameters,
    DefineNamedOwnPropertyParameters, EmbeddedHintParameter, FeedbackParameter, ForInParameters, ForOfNextParameters,
    GetIteratorParameters, GetTemplateObjectParameters, JSWasmCallParameters, LoadGlobalParameters, NamedAccess,
    PropertyAccess, SetPrototypePropertiesParameters, StoreGlobalParameters, ToObjectMode,
};
#[cfg(feature = "v8")]
use crate::src::compiler::js_typed_lowering::{
    JSTypedLoweringReduceJSLoadContextClosure, JSTypedLoweringReduceJSLoadContextClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::compiler::linkage::CallDescriptor;
#[cfg(feature = "v8")]
use crate::src::compiler::machine_operator::{
    AtomicLoadParameters, AtomicOpParameters, AtomicStoreParameters, LoadLaneParameters, LoadTransformParameters,
    S128ImmediateParameter, ShiftKind, StackSlotRepresentation, StoreLaneParameters, StorePairRepresentation,
    StoreRepresentation, TruncateKind,
};
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::pipeline::{
    NewBytecodeHandlerCompilationJobClosure, NewBytecodeHandlerCompilationJobTSAClosure,
    NewCSLinkageCodeStubBuiltinCompilationJobClosure, NewJSLinkageCodeStubBuiltinCompilationJobClosure,
};
#[cfg(feature = "v8")]
use crate::src::compiler::simplified_operator::{
    AllocateParameters, AssertNotNullParameters, BigIntOperationHint, BigIntOperationParameters, CheckBoundsParameters,
    CheckFloat64HoleParameters, CheckHomomorphicParameters, CheckIfParameters, CheckMapsParameters,
    CheckMinusZeroParameters, CheckParameters, CheckTaggedInputParameters, ElementAccess, ElementsTransition,
    ElementsTransitionWithMultipleSources, FastApiCallParameters, FieldAccess, GrowFastElementsParameters,
    LoadDictionaryFieldParameters, NewArgumentsElementsParameters, NumberOperationHint, NumberOperationParameters,
    ObjectAccess, SpeculativeBigIntAsNParameters, TransitionAndStoreElementParameters,
    TransitionAndStoreNonNumberElementParameters, TransitionAndStoreNumberElementParameters, WasmElementInfo,
    WasmFieldInfo,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceAssertTypesReducer, AssemblerOpInterfaceTypedOptimizationsReducer, EmitProjectionReducer,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Graph;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V, Word32};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::machine_lowering_reducer::{
    MachineLoweringReducerCreateSubstringClosure, MachineLoweringReducerCreateSubstringClosure_2,
    ReduceDoubleArrayMinMaxClosure, ReduceNewArrayClosure, ReduceStringLocaleCompareIntlClosure,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::EqWithLhs;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::phase::PipelineData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::type_inference_reducer::{
    AnalyzeClosure, TypeInferenceReducerRefineTypesAfterBranchClosure,
    TypeInferenceReducerRefineTypesAfterBranchClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::typer::{
    AddClosure, DivideClosure, MaxClosure, MinClosure, MultiplyClosure, PowerClosure, SubtractClosure,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::variable_reducer::VariableReducerMachineOptimizationReducerSelectLoweringReducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
#[cfg(feature = "v8")]
use crate::src::compiler::use_info::UseInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_compiler_definitions::WasmTypeCheckConfig;
#[cfg(feature = "v8")]
use crate::src::copies::base::once;
#[cfg(feature = "v8")]
use crate::src::copies::base::once::CallOnceClosureCodeRange;
#[cfg(feature = "v8")]
use crate::src::copies::lib::functional::{
    CREATE_POLICY_CALL_ONCE_CLOSURE, CREATE_POLICY_COLLECT_TEMPORARY_NATIVE_CONTEXT_TAGS_CLOSURE,
    CREATE_POLICY_REDUCE_STRING_LOCALE_COMPARE_INTL_CLOSURE, CREATE_POLICY_REFINE_TYPES_AFTER_BRANCH_CLOSURE,
    CREATE_POLICY_REFINE_TYPES_AFTER_BRANCH_CLOSURE_2,
    CREATE_POLICY_SET_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_CLOSURE,
    CREATE_POLICY_SET_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_CLOSURE_2,
    CREATE_POLICY_TRY_EMIT_INLINE_SMI_COMPARE_CLOSURE, CREATE_POLICY_TRY_EMIT_INLINE_SMI_COMPARE_CLOSURE_2,
};
#[cfg(feature = "v8")]
use crate::src::debug::debug::{ClearAllDebuggerHintsClosure, RemoveAllCoverageInfosClosure};
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::{GetPrivateMembersClosure, GetPrivateMembersClosure_2};
#[cfg(feature = "v8")]
use crate::src::debug::debug_scopes::{
    DeclaresLocalsClosure, GetVariableInfoClosure, ScopeIteratorScopeType, ScopeObjectClosure,
};
#[cfg(feature = "v8")]
use crate::src::execution::isolate::{Isolate, PromiseHandler};
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
#[cfg(feature = "v8")]
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
#[cfg(feature = "v8")]
use crate::src::heap::finalization_registry_cleanup_task::RunInternalClosure;
#[cfg(feature = "v8")]
use crate::src::heap::heap::Heap;
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::{ClearFlushedJsFunctionsClosure, ParallelItem, ProcessJSWeakRefsClosure};
#[cfg(feature = "v8")]
use crate::src::heap::scavenger::ProcessWeakCellsClosure;
#[cfg(feature = "v8")]
use crate::src::inspector::inspected_context::InspectedContext;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::String16;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{PropertyKey, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::abstract_code::AbstractCode;
#[cfg(feature = "v8")]
use crate::src::objects::code::Code;
#[cfg(feature = "v8")]
use crate::src::objects::compressed_slots::CompressedObjectSlot;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::NativeContext;
#[cfg(feature = "v8")]
use crate::src::objects::debug_objects::DebugInfo;
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::js_array::JSArray;
#[cfg(feature = "v8")]
use crate::src::objects::js_locale::GetKeywordValuesFromLocaleClosure;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::map_updater::{
    MapUpdaterCompleteInobjectSlackTrackingClosure, MapUpdaterCompleteInobjectSlackTrackingClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Boolean;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoClosure};
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
#[cfg(feature = "v8")]
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
#[cfg(feature = "v8")]
use crate::src::objects::union::Number;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::CollectTemporaryNativeContextTagsClosure;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecodes::Bytecode;
#[cfg(feature = "v8")]
use crate::src::roots::roots::RootIndex;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
#[cfg(feature = "v8")]
use crate::src::utils::boxed_float::{Float32, Float64};
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::{CanonicalEquality, CanonicalGroup, CanonicalSingletonGroup};
#[cfg(feature = "v8")]
use crate::src::wasm::module_compiler::{BigUnit, NonblockingPriorityUnit};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::NativeModuleCacheKey;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_js::{
    ImplSetMoreFunctionsCanBeSerializedCallbackClosure, WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;
#[cfg(feature = "v8")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::Maybe;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::{IdleTask, Task};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::hash_table::CallBuiltinPointerType;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{default_delete, unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::optional_2;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::type_traits::{
    CallWithU32, InvokeGenerateAsyncFromSyncIteratorPrototypeReturnImplClosure, __invoke_r_move, __invoke_r_void_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::{VectorI32Array, VectorI32Vector, VectorU16Vector, VectorU8Array16, VectorU8Vector};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::small_vector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::InlineCacheState;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    ActionIgnoreArgsU32, OnceActionIgnoreIncomingArguments, OnceActionIgnoreIncomingArgumentsU32, OnceImpl,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::{v8_context, v8_object, v8_script};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::common::EmbedderStackState;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_array_buffer::SharedArrayBuffer;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_callbacks::{CrashKeyId, GCCallbackFlags, GCType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_function_callback::FunctionCallbackInfo;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate::UseCounterFeature;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_message::Message;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_source_location::SourceLocation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::type_traits::InvokeGenerateAsyncFromSyncIteratorMethodClosure;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::ast::scopes::DeclarationScope;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::functional::function_ref::FunctionRef;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::SharedFlag;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::code_stub_assembler::{
    CodeStubAssemblerLoadMapBackPointerClosure, SelectConstantClosure, SelectConstantClosure_2,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::interface_descriptors::{
    CallTrampolineBaselineCompactDescriptor, CallTrampolineBaselineDescriptor,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::{BoolT, Float64T, Int32T, IntPtrT, RawPtrT, Uint16T, Uint32T};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::schedule;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::code_assembler::{CodeAssemblerLabel, TypedCodeAssemblerVariable};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::graph_reducer::Reduction;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node_observer::ObservableNodeState;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::vector::VectorBool;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::contexts::Context;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::descriptor_array::DescriptorArray;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::dictionary::NameDictionary;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::feedback_vector::FeedbackVector;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::hash_table::EphemeronHashTable;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_collection::{JSMapIterator, JSSetIterator};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_function::JSFunction;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_objects::{JSObject, JSReceiver};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_promise::JSPromise;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::oddball::Undefined;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::script::ScriptType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged_index::TaggedIndex;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::transitions::TransitionArray;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::{JSAny, JSAnyNotSmi, Union};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::parsing::parse_info::ParseInfo;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::tasks::cancelable_task::TryAbortResult;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::{CanonicalTypeIndex, Nullability};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api::{
    TestFastApiCallsStringClosure, TestFastApiCallsStringClosure_2, TestFastApiCallsStringClosure_3,
    TestFastApiCallsStringClosure_4, TestFastApiCallsStringClosure_5, TestFastApiCallsStringClosure_6,
    TestFastApiCallsStringClosure_7,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_code_stub_assembler::{
    TestAllocateNameDictionaryClosure, TestAllocateOrderedHashMapClosure, TestAllocateOrderedHashSetClosure,
    TestAllocateOrderedNameDictionaryClosure,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::BreakPointClosure;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bind_front_op {
    pub _empty: u8,
}

impl __bind_front_op {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy>(
        self,
        __args: Ptr<rt::MemberFn>,
        __args_2: Ptr<CanonicalEquality>,
        __args_3: T,
        __args_4: T,
    ) -> bool
    where
        Ptr<rt::MemberFn>:
            InvokeAnalyzeClosure<Ptr<CanonicalEquality>, T, T, bool, Ptr<Ptr<CanonicalEquality>>, Ptr<U>, Ptr<U>>,
    {
        invoke_canonical_equality::<_, U>(__args, __args_2, __args_3, __args_4)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bind_front_t<_BoundArgs0> {
    pub base: __perfect_forward_impl<_BoundArgs0>,
}

rt::derives!([_BoundArgs0: Copy] __bind_front_t<_BoundArgs0>, base: __perfect_forward_impl<_BoundArgs0>);

impl<T: Copy> __bind_front_t<Ptr<T>> {
    #[inline]
    pub unsafe fn new(p1: Ptr<rt::MemberFn>, p2: Ptr<T>) -> Self { Self { base: __perfect_forward_impl::new(p1, p2) } }
}

#[inline]
pub unsafe fn bind_front<T: Copy>(__f: Ptr<rt::MemberFn>, __args: Ptr<T>) -> __bind_front_t<Ptr<T>> {
    __bind_front_t::new(__f, __args)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bad_function_call {
    pub base: exception,
}

rt::derives!(bad_function_call, base: exception);

#[cfg(not(feature = "libv8.so"))]
impl bad_function_call {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: exception::new() };
        this.vptr = bad_function_call_vtable.p().cast::<usize>().add(2).cast();
        this
    }
}

#[cfg(feature = "torque_base")]
impl rt::Destroy for bad_function_call {
    #[inline(always)]
    unsafe fn destroy(this: *mut bad_function_call) { dispose_38(this) }
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __throw_bad_function_call() -> ! {
    let thrown = rt::exception::<bad_function_call>();
    *thrown.m() = bad_function_call::new();
    rt::throw(thrown, &[rt::Kind(c"NSt4__Cr17bad_function_callE", 0), rt::Kind(c"St9exception", 0)]);
    rt::uncaught()
}

#[inline]
pub unsafe fn __throw_bad_function_call_2() -> ! {
    __libcpp_verbose_abort_2(c"bad_function_call was thrown in -fno-exceptions mode".as_ptr())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __maybe_derive_from_unary_function {
    pub _empty: u8,
}

impl __maybe_derive_from_unary_function {
    #[inline]
    pub unsafe fn assign_move(&self, other: Self) -> Ptr<Self> { self.p() }
}

pub unsafe fn __is_null<T: Copy>(p1: T) -> bool { false }

pub unsafe fn __is_null_fn<T: Copy>(__ptr: Option<unsafe fn(T) -> bool>) -> bool { __ptr.is_none() }

pub unsafe fn __is_null_fn_2<T: Copy, U: Copy, V: Copy>(__ptr: Option<unsafe fn(T, U) -> V>) -> bool { __ptr.is_none() }

pub unsafe fn __is_null_fn_3<T: Copy>(__ptr: Option<unsafe fn(*mut T)>) -> bool { __ptr.is_none() }

pub unsafe fn __is_null_member(__ptr: rt::MemberFn) -> bool { __ptr.is_none() }

/// Storage for a functor object, to be used with __policy to manage copy and
/// destruction.
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct __policy_storage {
    pub __small: [i8; size_of::<Ptr<rt::c_void>>() * 2],
}

impl __policy_storage {
    #[inline(always)]
    pub unsafe fn __large(&self) -> Ptr<Ptr<rt::c_void>> { Ptr::new(&raw const self.__small as *mut Ptr<rt::c_void>) }
}

/// Policy contains information about how to copy, destroy, and move the
/// underlying functor. You can think of it as a vtable of sorts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __policy {
    /// Used to copy or destroy __large values. null for trivial objects.
    pub __clone: Option<unsafe extern "C" fn(*const rt::c_void) -> *mut rt::c_void>,
    pub __destroy: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    /// True if this is the null policy (no value).
    pub __is_null: bool,
    /// The target type. May be null if RTTI is disabled.
    pub __type_info: Ptr<type_info>,
}

impl __policy {
    /// Returns a pointer to a static policy object suitable for the functor
    /// type.
    #[inline]
    pub unsafe fn __create<_Fun: Copy>() -> Ptr<Self>
    where
        _Fun: Policy,
    {
        <_Fun as Policy>::value().p()
    }

    #[inline]
    pub unsafe fn __large_clone<_Fun: Copy>(__s: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let f = __s.cast::<_Fun>();
        rt::new_at(rt::operator_new(size_of::<_Fun>()).cast::<_Fun>(), *f).cast()
    }

    #[inline]
    pub unsafe fn __large_clone_3<_Fun: Copy>(__s: Ptr<rt::c_void>) -> Ptr<rt::c_void>
    where
        _Fun: NewWithZone<Ptr<_Fun>, false, (), (), (), false>,
    {
        let f = __s.cast::<_Fun>();
        rt::new_at(
            rt::operator_new(size_of::<_Fun>()).cast::<_Fun>(),
            <_Fun as NewWithZone<Ptr<_Fun>, false, (), (), (), false>>::new(f),
        )
        .cast()
    }

    #[inline]
    pub unsafe fn __large_clone_4<_Fun: Copy>(__s: Ptr<rt::c_void>) -> Ptr<rt::c_void>
    where
        _Fun: NewCopyGenerateExportedMacrosAssemblerClosure,
    {
        let f = __s.cast::<_Fun>();
        rt::new_at(
            rt::operator_new(size_of::<_Fun>()).cast::<_Fun>(),
            <_Fun as NewCopyGenerateExportedMacrosAssemblerClosure>::new_copy(f),
        )
        .cast()
    }

    #[inline]
    pub unsafe fn __large_clone_2<_Fun: Copy>(__s: Ptr<rt::c_void>) -> Ptr<rt::c_void>
    where
        _Fun: NewCopyTestBodyClosure,
    {
        let f = __s.cast::<_Fun>();
        rt::new_at(rt::operator_new(size_of::<_Fun>()).cast::<_Fun>(), <_Fun as NewCopyTestBodyClosure>::new_copy(*f))
            .cast()
    }

    #[inline]
    pub unsafe fn __large_destroy<_Fun: Copy>(__s: Ptr<rt::c_void>) {
        if !__s.cast::<_Fun>().is_null() {
            rt::operator_delete(__s);
        }
    }

    #[inline]
    pub unsafe fn __large_destroy_impl<T: Copy, U: Copy>(__s: Ptr<rt::c_void>) {
        if !__s.cast::<ActionIgnoreArgs<ReturnActionImpl<T, U>>>().is_null() {
            __s.cast::<ActionIgnoreArgs<ReturnActionImpl<T, U>>>().destroy();
            rt::operator_delete(__s);
        }
    }

    #[inline]
    pub unsafe fn __large_destroy_std_function_adaptor<T: Copy>(__s: Ptr<rt::c_void>) {
        if !__s.cast::<StdFunctionAdaptor<T>>().is_null() {
            __s.cast::<StdFunctionAdaptor<T>>().destroy();
            rt::operator_delete(__s);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __large_destroy_action_adaptor<T: Copy>(__s: Ptr<rt::c_void>) {
        if !__s.cast::<ActionAdaptor<T>>().is_null() {
            __s.cast::<ActionAdaptor<T>>().destroy();
            rt::operator_delete(__s);
        }
    }
}

pub static CREATE_POLICY: rt::Const<__policy> = rt::Const::new(rt::zeroed());

impl __policy {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn __create_empty() -> Ptr<Self> { CREATE_EMPTY_POLICY.p() }

    #[inline]
    pub unsafe fn __create_empty_2() -> Ptr<Self> { CREATE_EMPTY_POLICY_2.p() }
}

#[cfg(feature = "torque_base")]
pub static CREATE_EMPTY_POLICY: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: true,
    __type_info: VOID_TYPE_INFO.p().cast(),
});

pub static CREATE_EMPTY_POLICY_2: rt::Const<__policy> =
    rt::Const::new(__policy { __clone: None, __destroy: None, __is_null: true, __type_info: Ptr::null() });

pub trait Policy: Sized {
    unsafe fn value() -> &'static rt::Const<__policy>;
}

#[cfg(feature = "torque_base")]
rt::forward!(WriteFieldOffsetGetterClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_WRITE_FIELD_OFFSET_GETTER_CLOSURE);
#[cfg(feature = "torque_base")]
rt::forward!(Option<unsafe fn(*mut JsonValue)> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_FN);
#[cfg(feature = "torque_base")]
rt::forward!(ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(CodeAssemblerTesterClosure_6 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(SharedFunctionInfoClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "cctest")]
rt::forward!(TestFastApiCallsStringClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(NewCSLinkageCodeStubBuiltinCompilationJobClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(PowerClosure<32> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerLoadFastPropertiesClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(ReduceArrayPrototypeIndexOfIncludesClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(NewBytecodeHandlerCompilationJobClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(TryEmitInlineSmiCompareClosure<{ Operation::LessThanOrEqual as u8 }, { builtin::LessThanOrEqual_SignedSmall_Baseline }, { builtin::LessThanOrEqual_Generic_Baseline }> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestShrinkClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(SelectConstantClosure<UintPtrT> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestSloppyEqualityFactoryOperatorChangeClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestShrinkClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestAtFullCapacityClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestUpdateAtBoundariesClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(SelectConstantClosure<Uint32T> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(BinaryOpWithFeedbackWithoutDispatchClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(MinClosure<64> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerFillFixedArrayWithValueClosure_4<IntPtrT> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(AllocateConsStringClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(DivideClosure<32> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestBeyondInitialGroupClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(AccessorAssemblerLazyLoadICParametersClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Decrement as u8 }> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestUpdateAtBoundariesClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestSimpleDeleteClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "cctest")]
rt::forward!(TestAllocateOrderedHashSetClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GetResultValueForHoleClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestResize2Closure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ConfigurationClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(Option<unsafe fn(*const Graph) -> bool> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(CallOnceClosure<StartupData> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(GetKeywordValuesFromLocaleClosure<Collator> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(StoreICFrequentHandlerClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(RunInternalClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "tests")]
rt::forward!(CodeAssemblerTesterClosure_8 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(SelectConstantClosure_2<Int32T> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(JSCallReducerAssemblerFor1ZeroUntilClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestShrinkToInitialClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(ClearFlushedJsFunctionsClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerFillFixedArrayWithValueClosure_4<Smi> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestModuleSharingBetweenIsolatesClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(CodeAssemblerTesterClosure_9 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(RunWasmI32DivUOnDifferentRegistersClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(MapUpdaterCompleteInobjectSlackTrackingClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(ForOfNextHelperClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "redline")]
rt::forward!(PickGeneratorClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(JSEqualClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestSloppyEqualityFactoryOperatorChangeClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(GetKeywordValuesFromLocaleClosure<Calendar> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(BinaryOpAssemblerGenerateSubtractWithFeedbackClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
rt::forward!(plus<u32> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(once::CallOnceClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(ObjectToStringAssemblerGenerateObjectToStringImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "cctest")]
rt::forward!(TestAllocateOrderedHashMapClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(MinClosure<32> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(LogicalAnyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(JSTypedLoweringReduceJSLoadContextClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(AddClosure<32> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(MicrotaskQueueTestVisitRootTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(AllocateConsStringClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(TaggedToWord32OrBigIntImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(FindKeyIndexForInsertionClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestBeyondInitialGroupClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(CallOnceClosure<rt::c_void> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
rt::forward!(rt::MemberFn as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(LoadAndNormalizeFixedArrayElementClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(ClearAllDebuggerHintsClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut Heap, usize, usize, bool)> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ValueSerializerTestWithHostObjectClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestReAddSameKeyClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(ReduceStringPrototypeSubstringClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(RunWasmI64RemUOnDifferentRegistersClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(SelectConstantClosure<Int32T> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateAsyncFromSyncIteratorPrototypeNextImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(SelectConstantClosure_2<IntPtrT> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(MaxClosure<64> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(RegExpBuiltinsAssemblerRegExpInitializeClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateConstructWithSpreadWithFeedbackImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerToNumberInlineClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(MicrotaskQueueTestBufferGrowthTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(DivideClosure<64> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateConstructWithSpreadBaselineImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(SelectConstantClosure<Smi> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestRehashInplaceClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateWeakMapPrototypeGetOrInsertImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestDeleteAtBoundariesClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(PostingThreadRunClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(ProcessWeakCellsClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(SpeculativeNumberEqualClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(MicrotaskQueueTestVisitRootTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(ObjectToStringAssemblerGenerateObjectToStringImplClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestShrinkOnDeleteClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "cctest")]
rt::forward!(Option<unsafe fn() -> MaybeLocal<Value>> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CallIteratorNextClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(NewJSLinkageCodeStubBuiltinCompilationJobClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateUnaryOpAndTryPatchCodeClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestAtFullCapacityClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "cctest")]
rt::forward!(TestFastApiCallsStringClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(NewBytecodeHandlerCompilationJobTSAClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "cctest")]
rt::forward!(TestArgumentsForEachClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "tests")]
rt::forward!(CodeAssemblerTesterClosure_4 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(JSCallReducerAssemblerClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(BinaryOpAssemblerGenerateModulusWithFeedbackClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(AddClosure<64> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(TryEmitInlineSmiCompareClosure<{ Operation::LessThan as u8 }, { builtin::LessThan_SignedSmall_Baseline }, { builtin::LessThan_Generic_Baseline }> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ValueSerializerTestWithHostObjectClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(BreakPointClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(SelectConstantClosure_2<Object> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestResize1Closure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(DeclaresLocalsClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(GetVariableInfoClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(TypeInferenceReducerRefineTypesAfterBranchClosure_2<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "tests")]
rt::forward!(CodeAssemblerTesterClosure_5 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(BinaryOpAssemblerGenerateDivideWithFeedbackClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(NegateClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerHasPropertyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestAllocationClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestShrinkOnDeleteClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
rt::forward!(Option<unsafe fn(u8) -> bool> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestSameH2Closure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestAddAtBoundariesClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(LanguageServerMessageInitializeRequestTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CallJSWithSpreadAndDispatchClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(SubtractClosure<32> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "tests")]
rt::forward!(CodeAssemblerTesterClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateBinaryOpAndTryPatchCodeClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(LoadICFieldClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestSameH2Closure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestResize1Closure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateWasmStringToLowerCaseIntlImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(MaxClosure<32> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateWeakCollectionSetImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(ScopeObjectClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestOverwritePresentAtBoundariesClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(MultiplyClosure<64> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "shell")]
rt::forward!(CallOnceClosure<FunctionCallbackInfo<Value>> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateConstructForwardAllArgsBaselineImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(RunPromiseHookClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(AccessorAssemblerLazyLoadICParametersClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GetPropertyAssemblerGenerateGetPropertyImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(SetTimeAndWakeUpRunnerClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(RunWasmI64DivUOnDifferentRegistersClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestSimpleDeleteClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "cctest")]
rt::forward!(TestFastApiCallsStringClosure_7 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(MapUpdaterCompleteInobjectSlackTrackingClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "redline")]
rt::forward!(ProcessCrashClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
rt::forward!(Option<unsafe fn(i32, i32) -> i32> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(HandleStoreFieldAndReturnClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "redline")]
rt::forward!(StartClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerLoadFastPropertiesClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestSimpleUpdateClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateConstructBaselineImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(SelectConstantClosure<Boolean> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(SelectConstantClosure_2<UintPtrT> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(MoveElementsClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "cctest")]
rt::forward!(TestFastApiCallsStringClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(GTestTestAdaptorTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(ReduceStringPrototypeSliceClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerLoadMapBackPointerClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "redline")]
rt::forward!(ShellReduceClosure_4 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "cctest")]
rt::forward!(TestFastApiCallsStringClosure_4 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(JSTypedLoweringReduceJSLoadContextClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(ObjectToStringAssemblerGenerateObjectToStringImplClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(RunWasmI32RemUOnDifferentRegistersClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
rt::forward!(plus<u16> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(JSCallReducerAssemblerFor1ZeroUntilClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
rt::forward!(Option<unsafe fn(*const i8) -> bool> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestAddAtBoundariesClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(Closure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CopyToFixedArrayWithHolesClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(AccessorAssemblerLazyLoadICParametersClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "cctest")]
rt::forward!(Closure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(PowerClosure<64> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(GetPrivateMembersClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestReAddSameKeyClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(SetupBuiltinsInternalClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateConstructForwardAllArgsWithFeedbackImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(RemoveAllCoverageInfosClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(SharedSwissTableTestsTestEmptyClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "cctest")]
rt::forward!(test_disasm_regex_helper::Closure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(ProcessJSWeakRefsClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(TryEmitInlineSmiCompareClosure<{ Operation::GreaterThanOrEqual as u8 }, { builtin::GreaterThanOrEqual_SignedSmall_Baseline }, { builtin::GreaterThanOrEqual_Generic_Baseline }> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestShrinkToInitialClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(InstanceType) -> bool> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(LanguageServerMessageGotoDefinitionTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerGetFunctionContextSlotInitialValueClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "cctest")]
rt::forward!(TestAllocateNameDictionaryClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(SelectConstantClosure_2<Smi> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(EscapeAnalysisClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "tests")]
rt::forward!(CodeAssemblerTesterClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "redline")]
rt::forward!(RunClosure_4 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(LanguageServerMessageGotoDefinitionTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(GetPrivateMembersClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "redline")]
rt::forward!(RunSelftestClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestDeleteAtBoundariesClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(JSCallReducerAssemblerForZeroUntilClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(BuildFastArrayForEachClosure<IntPtrT> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(JSCallReducerAssemblerForZeroUntilClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(RunWasmI32ShrUOnDifferentRegistersClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(SelectConstantClosure<Object> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "cctest")]
rt::forward!(TestAllocateOrderedNameDictionaryClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(SubtractClosure<64> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Increment as u8 }> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(TryEmitInlineSmiCompareClosure<{ Operation::GreaterThan as u8 }, { builtin::GreaterThan_SignedSmall_Baseline }, { builtin::GreaterThan_Generic_Baseline }> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(SelectConstantClosure_2<Boolean> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestSimpleUpdateClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(BuildFastArrayForEachClosure<Smi> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(RegExpBuiltinsAssemblerRegExpInitializeClosure_4 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
rt::forward!(Option<unsafe fn(i16, i16) -> i16> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(ArbitraryFlagsClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GetPropertyAssemblerGenerateGetPropertyImplClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "tests")]
rt::forward!(CodeAssemblerTesterClosure_7 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestResize2Closure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestSimpleAddClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateConstructWithFeedbackImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(SelectConstantClosure_2<Uint32T> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "cctest")]
rt::forward!(TestFastApiCallsStringClosure_5 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestAllocationClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(RunWasmI64ShrUOnDifferentRegistersClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(GenerateStringToLowerCaseIntlImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(CodeAssemblerTesterClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(HandleLoadFieldClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "cctest")]
rt::forward!(TestFastApiCallsStringClosure_6 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "v8")]
rt::forward!(MultiplyClosure<32> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerLoadMapBackPointerClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestRehashInplaceClosure<RuntimeTestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(SelectConstantClosure<IntPtrT> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(TestSimpleAddClosure<CSATestRunner> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(Option<unsafe fn(*mut CodeAssemblerState)> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY);
#[cfg(feature = "unittests")]
rt::forward!(GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducerCreateSubstringClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_CREATE_SUBSTRING_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_7);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR);
#[cfg(feature = "builtins")]
rt::forward!(function_3<TNode<Name>> as Policy: value() -> &'static rt::Const<__policy> = &functional::CREATE_POLICY_FN);
#[cfg(feature = "unittests")]
rt::forward!(ActionAdaptor<function_18> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_ACTION_ADAPTOR_8);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_FILL_FIXED_ARRAY_WITH_VALUE_CLOSURE);
#[cfg(feature = "v8")]
rt::forward!(CollectTemporaryNativeContextTagsClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_COLLECT_TEMPORARY_NATIVE_CONTEXT_TAGS_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(ReplaceMatchesClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_REPLACE_MATCHES_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(RegExpBuiltinsAssemblerRegExpInitializeClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_REGEXP_INITIALIZE_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_15);
#[cfg(feature = "builtins")]
rt::forward!(FindKeyIndexForKeyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_FIND_KEY_INDEX_FOR_KEY_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerToLengthInlineClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TO_LENGTH_INLINE_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(BuildAppendJSArrayClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_BUILD_APPEND_JS_ARRAY_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(ConstructNewResultFromMatchInfoClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_CONSTRUCT_NEW_RESULT_FROM_MATCH_INFO_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(AllocAndCopyStringCharactersClosure<String> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_ALLOC_AND_COPY_STRING_CHARACTERS_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(GenerateObjectAssignImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_OBJECT_ASSIGN_IMPL_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(CopyRangeClosureSmi as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_COPY_RANGE_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_8);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerFillFixedArrayWithValueClosure<Smi> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_FILL_FIXED_ARRAY_WITH_VALUE_CLOSURE_2);
#[cfg(feature = "unittests")]
rt::forward!(TSSimd256VerifyScopeClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TS_SIMD256_VERIFY_SCOPE_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(MachineLoweringReducerCreateSubstringClosure_2<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_CREATE_SUBSTRING_CLOSURE_2);
#[cfg(feature = "builtins")]
rt::forward!(SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_SET_OR_COPY_DATA_PROPERTIES_CLOSURE_2);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_7);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_9);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_8);
#[cfg(feature = "unittests")]
rt::forward!(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_14);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_10);
#[cfg(feature = "builtins")]
rt::forward!(GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_PROTOTYPE_RETURN_IMPL_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_3);
#[cfg(feature = "builtins")]
rt::forward!(AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_METHOD_CLOSURE_2);
#[cfg(feature = "unittests")]
rt::forward!(LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_17);
#[cfg(feature = "builtins")]
rt::forward!(AllocAndCopyStringCharactersClosure<RawPtrT> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_ALLOC_AND_COPY_STRING_CHARACTERS_CLOSURE_2);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_12);
#[cfg(feature = "unittests")]
rt::forward!(GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE);
#[cfg(feature = "v8")]
rt::forward!(MachineLoweringReducerCreateSubstringClosure_2<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as Policy: value() -> &'static rt::Const<__policy> = &crate::src::copies::lib::functional::CREATE_POLICY_CREATE_SUBSTRING_CLOSURE_2);
#[cfg(feature = "v8")]
rt::forward!(WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_SET_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_CLOSURE_2);
#[cfg(feature = "unittests")]
rt::forward!(ReduceDoubleArrayMinMaxClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_REDUCE_DOUBLE_ARRAY_MIN_MAX_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(GenerateAsyncGeneratorReturnImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_ASYNC_GENERATOR_RETURN_IMPL_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(LogicalAnyClosureTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_LOGICAL_ANY_CLOSURE_2);
#[cfg(feature = "unittests")]
rt::forward!(ActionAdaptor<function_17> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_ACTION_ADAPTOR_6);
#[cfg(feature = "builtins")]
rt::forward!(ExtractToFixedArrayClosure<IntPtrT> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_EXTRACT_TO_FIXED_ARRAY_CLOSURE_2);
#[cfg(feature = "torque_base")]
rt::forward!(GenerateMacroFunctionDeclarationClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_MACRO_FUNCTION_DECLARATION_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_9);
#[cfg(feature = "torque_base")]
rt::forward!(GenerateArrayLengthClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_ARRAY_LENGTH_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_5);
#[cfg(feature = "builtins")]
rt::forward!(BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_ADD_CONSTRUCTOR_ENTRIES_FROM_FAST_JS_ARRAY_CLOSURE);
#[cfg(feature = "redline")]
rt::forward!(RunClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_RUN_CLOSURE_2);
#[cfg(feature = "builtins")]
rt::forward!(AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_METHOD_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(CloneElementsOfFixedArrayClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_CLONE_ELEMENTS_OF_FIXED_ARRAY_CLOSURE);
#[cfg(feature = "redline")]
rt::forward!(PickRelatedClosure<Program> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_PICK_RELATED_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_13);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_U32_ONCE_IMPL);
#[cfg(feature = "builtins")]
rt::forward!(GenerateStringPrototypeReplaceImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_STRING_PROTOTYPE_REPLACE_IMPL_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(ReduceNewArrayClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_REDUCE_NEW_ARRAY_CLOSURE);
#[cfg(feature = "redline")]
rt::forward!(RunClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_RUN_CLOSURE_3);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_3);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_6);
#[cfg(feature = "unittests")]
rt::forward!(ActionAdaptor<function_2<*mut v8_isolate::Isolate>> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_ACTION_ADAPTOR_3);
#[cfg(feature = "builtins")]
rt::forward!(StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_STRING_FROM_CHAR_CODE_IMPL_CLOSURE_2);
#[cfg(feature = "builtins")]
rt::forward!(CheckClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_CHECK_CLOSURE);
#[cfg(feature = "v8")]
rt::forward!(ReduceDoubleArrayMinMaxClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as Policy: value() -> &'static rt::Const<__policy> = &crate::src::copies::lib::functional::CREATE_POLICY_REDUCE_DOUBLE_ARRAY_MIN_MAX_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_20);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_11);
#[cfg(feature = "builtins")]
rt::forward!(CopyRangeClosureObject as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_COPY_RANGE_CLOSURE_2);
#[cfg(feature = "builtins")]
rt::forward!(BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_ADD_CONSTRUCTOR_ENTRIES_FROM_FAST_JS_ARRAY_CLOSURE_2);
#[cfg(feature = "builtins")]
rt::forward!(GenerateStringPrototypeSplitImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_STRING_PROTOTYPE_SPLIT_IMPL_CLOSURE);
#[cfg(feature = "v8")]
rt::forward!(ReduceStringLocaleCompareIntlClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_REDUCE_STRING_LOCALE_COMPARE_INTL_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(ActionIgnoreArgsSharedArrayBuffer as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_SHARED_ARRAY_BUFFER);
#[cfg(feature = "builtins")]
rt::forward!(SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_SET_OR_COPY_DATA_PROPERTIES_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(ActionAdaptor_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_ACTION_ADAPTOR_7);
#[cfg(feature = "v8")]
rt::forward!(MachineLoweringReducerCreateSubstringClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as Policy: value() -> &'static rt::Const<__policy> = &crate::src::copies::lib::functional::CREATE_POLICY_CREATE_SUBSTRING_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(LookupLinearClosure<DescriptorArray> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_LOOKUP_LINEAR_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_11);
#[cfg(feature = "builtins")]
rt::forward!(AddConstructorEntriesFromSetClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_ADD_CONSTRUCTOR_ENTRIES_FROM_SET_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(GenerateCloneObjectICSlowClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_CLONE_OBJECT_IC_SLOW_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_REDUCTION);
#[cfg(feature = "torque_base")]
rt::forward!(VisitClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_VISIT_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(ReduceStringLocaleCompareIntlClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer> as Policy: value() -> &'static rt::Const<__policy> = &crate::test_::unittests::copies::lib::functional::CREATE_POLICY_REDUCE_STRING_LOCALE_COMPARE_INTL_CLOSURE);
#[cfg(feature = "redline")]
rt::forward!(ShellReduceClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_REDUCE_CLOSURE_3);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerHasPropertyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_HAS_PROPERTY_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(HandleStoreICProtoHandlerClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_HANDLE_STORE_IC_PROTO_HANDLER_CLOSURE);
#[cfg(feature = "torque_base")]
rt::forward!(ImplementationVisitorGenerateExportedMacrosAssemblerClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_2);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_12);
#[cfg(feature = "v8")]
rt::forward!(ImplSetMoreFunctionsCanBeSerializedCallbackClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_SET_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<OnceImpl<i32, usize>> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_USIZE_ONCE_IMPL);
#[cfg(feature = "builtins")]
rt::forward!(CopyStringCharactersClosure<RawPtrT> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_COPY_STRING_CHARACTERS_CLOSURE_2);
#[cfg(feature = "redline")]
rt::forward!(PickRelatedClosure<Generator> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_PICK_RELATED_CLOSURE_3);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_10);
#[cfg(feature = "unittests")]
rt::forward!(ActionAdaptor<function_2<*mut Node, Reduction>> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_ACTION_ADAPTOR_4);
#[cfg(feature = "builtins")]
rt::forward!(RegExpMatchGlobalClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_REGEXP_MATCH_GLOBAL_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_4);
#[cfg(feature = "builtins")]
rt::forward!(CallReceiverClosure<CallTrampolineBaselineCompactDescriptor> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_CALL_RECEIVER_CLOSURE_2);
#[cfg(feature = "builtins")]
rt::forward!(ExtractToFixedArrayClosure<Smi> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_EXTRACT_TO_FIXED_ARRAY_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_6);
#[cfg(feature = "redline")]
rt::forward!(ShellReduceClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_REDUCE_CLOSURE);
#[cfg(feature = "redline")]
rt::forward!(PickRelatedClosure<Mutator> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_PICK_RELATED_CLOSURE_2);
#[cfg(feature = "unittests")]
rt::forward!(ReturnActionImpl<i32, usize> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_USIZE_IMPL);
#[cfg(feature = "testing")]
rt::forward!(ConnectSessionClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_CONNECT_SESSION_CLOSURE);
#[cfg(feature = "cctest")]
rt::forward!(CallFunctionWithStackPointerChecksClosure as Policy: value() -> &'static rt::Const<__policy> = &crate::test_::cctest::copies::lib::functional::CREATE_POLICY);
#[cfg(feature = "builtins")]
rt::forward!(FastCloneJSObjectClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_FAST_CLONE_JS_OBJECT_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(ActionIgnoreArgsU32 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_U32_IMPL);
#[cfg(feature = "unittests")]
rt::forward!(WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_16);
#[cfg(feature = "redline")]
rt::forward!(PickRelatedClosure<FakeComponent> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_PICK_RELATED_CLOSURE_4);
#[cfg(feature = "v8")]
rt::forward!(ReduceNewArrayClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>> as Policy: value() -> &'static rt::Const<__policy> = &crate::src::copies::lib::functional::CREATE_POLICY_REDUCE_NEW_ARRAY_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(ActionAdaptor<function_3<usize>> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_ACTION_ADAPTOR);
#[cfg(feature = "testing")]
rt::forward!(CreateContextClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_CREATE_CONTEXT_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(CallReceiverClosure<CallTrampolineBaselineDescriptor> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_CALL_RECEIVER_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(CopyStringCharactersClosure<String> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_COPY_STRING_CHARACTERS_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(RegExpBuiltinsAssemblerRegExpInitializeClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_REGEXP_INITIALIZE_CLOSURE_2);
#[cfg(feature = "unittests")]
rt::forward!(LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_18);
#[cfg(feature = "v8")]
rt::forward!(TryEmitInlineSmiCompareClosure_2<{ Operation::StrictEqual as u8 }, { builtin::StrictEqual_SignedSmall_Baseline }, { builtin::StrictEqual_Generic_Baseline }> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TRY_EMIT_INLINE_SMI_COMPARE_CLOSURE_2);
#[cfg(feature = "redline")]
rt::forward!(FuzzOneClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_FUZZ_ONE_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_2);
#[cfg(feature = "unittests")]
rt::forward!(ActionAdaptor<function_2<*mut v8_isolate::Isolate, MaybeLocal<v8_object::Object>>> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_ACTION_ADAPTOR_5);
#[cfg(feature = "v8")]
rt::forward!(TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_REFINE_TYPES_AFTER_BRANCH_CLOSURE_2);
#[cfg(feature = "unittests")]
rt::forward!(LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_19);
#[cfg(feature = "builtins")]
rt::forward!(MakeVectorSlotFeedbackUpdaterClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_MAKE_VECTOR_SLOT_FEEDBACK_UPDATER_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(ActionAdaptor<function_6> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_ACTION_ADAPTOR_2);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_13);
#[cfg(feature = "builtins")]
rt::forward!(LookupLinearClosure<TransitionArray> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_LOOKUP_LINEAR_CLOSURE_2);
#[cfg(feature = "builtins")]
rt::forward!(GenerateStringPrototypeMatchAllImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_STRING_PROTOTYPE_MATCH_ALL_IMPL_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(GenerateArrayPrototypePushImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_ARRAY_PROTOTYPE_PUSH_IMPL_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(GenerateCreateObjectFromSlowBoilerplateHelperImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_CREATE_OBJECT_FROM_SLOW_BOILERPLATE_HELPER_IMPL_CLOSURE);
#[cfg(feature = "redline")]
rt::forward!(ShellReduceClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_REDUCE_CLOSURE_2);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerToLengthInlineClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TO_LENGTH_INLINE_CLOSURE_2);
#[cfg(feature = "v8")]
rt::forward!(TryEmitInlineSmiCompareClosure_2<{ Operation::Equal as u8 }, { builtin::Equal_SignedSmall_Baseline }, { builtin::Equal_Generic_Baseline }> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TRY_EMIT_INLINE_SMI_COMPARE_CLOSURE);
#[cfg(feature = "v8")]
rt::forward!(CallOnceClosureCodeRange as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_CALL_ONCE_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(LogicalAnyClosureBoolT as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_LOGICAL_ANY_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_ASYNC_FROM_SYNC_ITERATOR_PROTOTYPE_THROW_IMPL_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_GENERATE_STRING_FROM_CHAR_CODE_IMPL_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(ExitPointClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_EXIT_POINT_CLOSURE);
#[cfg(feature = "builtins")]
rt::forward!(CodeStubAssemblerToNumberInlineClosure as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TO_NUMBER_INLINE_CLOSURE);
#[cfg(feature = "redline")]
rt::forward!(RunClosure_3 as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_RUN_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_5);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_4);
#[cfg(feature = "v8")]
rt::forward!(TypeInferenceReducerRefineTypesAfterBranchClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_REFINE_TYPES_AFTER_BRANCH_CLOSURE);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure> as Policy: value() -> &'static rt::Const<__policy> = &CREATE_POLICY_TEST_BODY_CLOSURE_STD_FUNCTION_ADAPTOR_14);

pub trait NewCopyGenerateExportedMacrosAssemblerClosure: Sized {
    unsafe fn new_copy(other: Ptr<Self>) -> Self;
}

pub trait NewCopyTestBodyClosure: Sized {
    unsafe fn new_copy(other: Self) -> Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __policy_func<T> {
    /// Inline storage for small objects.
    pub __buf: __policy_storage,
    pub __func: Option<T>,
    /// The policy that describes how to move / copy / destroy __buf_. Never
    /// null, even if the function is empty.
    pub __policy: Ptr<__policy>,
}

#[cfg(feature = "unittests")]
pub type __policy_func_2 =
    __policy_func<unsafe fn(*const __policy_storage, *const vector<FuzzBinopOp, allocator<FuzzBinopOp>>) -> bool>;

#[cfg(feature = "v8")]
pub type __policy_func_3 =
    __policy_func<unsafe fn(*const __policy_storage, *mut ostream, *const Graph, *mut BlockIndex) -> bool>;

#[cfg(feature = "v8")]
pub type __policy_func_4 =
    __policy_func<unsafe fn(*const __policy_storage, *mut ostream, *const Graph, *mut OpIndex) -> bool>;

#[cfg(feature = "unittests")]
pub type __policy_func_5 =
    __policy_func<unsafe fn(*const __policy_storage, *mut FunctionRef<unsafe fn(usize) -> bool>) -> bool>;

#[cfg(feature = "v8")]
pub type __policy_func_6 = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut DirectHandle<String>,
        *mut DirectHandle<Object, Handle<Object>>,
        u32,
    ) -> bool,
>;

pub type __policy_func_7 = __policy_func<unsafe fn(*const __policy_storage, i32, isize, f32, f64) -> f64>;

pub type __policy_func_8 = __policy_func<unsafe fn(*const __policy_storage, i32, i32, *mut bool) -> i32>;

pub type __policy_func_9 = __policy_func<unsafe fn(*const __policy_storage, isize, isize, *mut bool) -> isize>;

#[cfg(feature = "builtins")]
pub type __policy_func_10 = __policy_func<
    unsafe fn(*const __policy_storage, *mut TNode<NativeContext>) -> pair<TNode<JSFunction>, TNode<JSFunction>>,
>;

#[cfg(feature = "benchmarks")]
pub type __policy_func_11 = __policy_func<
    unsafe fn(*const __policy_storage, i32) -> unique_ptr<ThreadRunnerBase, default_delete<ThreadRunnerBase>>,
>;

#[cfg(feature = "unittests")]
pub type __policy_func_12 =
    __policy_func<unsafe fn(*mut vector<value::Value, allocator<value::Value>>, *const __policy_storage)>;

pub type __policy_func_13 = __policy_func<unsafe fn(*mut vector<i8, allocator<i8>>, *const __policy_storage)>;

pub type __policy_func_14 = __policy_func<unsafe fn(*mut vector<f64, allocator<f64>>, *const __policy_storage)>;

pub type __policy_func_15 = __policy_func<unsafe fn(*mut vector<i32, allocator<i32>>, *const __policy_storage)>;

#[cfg(feature = "redline")]
pub type __policy_func_16 =
    __policy_func<unsafe fn(*mut vector<Ptr<Expression>, allocator<Ptr<Expression>>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_17 =
    __policy_func<unsafe fn(*mut vector<MapValueString, allocator<MapValueString>>, *const __policy_storage)>;

pub type __policy_func_18 =
    __policy_func<unsafe fn(*mut vector<SetI32AllocatorI32, allocator<SetI32AllocatorI32>>, *const __policy_storage)>;

pub type __policy_func_19 = __policy_func<unsafe fn(*mut vector<string, allocator<string>>, *const __policy_storage)>;

pub type __policy_func_20 = __policy_func<
    unsafe fn(*mut vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>, *const __policy_storage),
>;

pub type __policy_func_21 =
    __policy_func<unsafe fn(*mut vector<TupleI32I32U8, allocator<TupleI32I32U8>>, *const __policy_storage)>;

pub type __policy_func_22 =
    __policy_func<unsafe fn(*mut vector<tuple_1_2, allocator<tuple_1_2>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_23 = __policy_func<
    unsafe fn(*mut vector<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>>, *const __policy_storage),
>;

#[cfg(feature = "unittests")]
pub type __policy_func_24 =
    __policy_func<unsafe fn(*mut vector<TupleI32Set, allocator<TupleI32Set>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_25 = __policy_func<
    unsafe fn(
        *mut vector<TupleStringBasicStringString, allocator<TupleStringBasicStringString>>,
        *const __policy_storage,
    ),
>;

pub type __policy_func_26 = __policy_func<
    unsafe fn(
        *mut vector<TupleStringBasicStringFlagsU8, allocator<TupleStringBasicStringFlagsU8>>,
        *const __policy_storage,
    ),
>;

pub type __policy_func_27 = __policy_func<
    unsafe fn(
        *mut vector<TupleStringBasicStringFlagsU16, allocator<TupleStringBasicStringFlagsU16>>,
        *const __policy_storage,
    ),
>;

#[cfg(feature = "unittests")]
pub type __policy_func_28 = __policy_func<
    unsafe fn(*mut vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>, *const __policy_storage),
>;

#[cfg(feature = "unittests")]
pub type __policy_func_29 =
    __policy_func<unsafe fn(*mut vector<TupleI32VectorI32, allocator<TupleI32VectorI32>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_30 =
    __policy_func<unsafe fn(*mut vector<TupleModule, allocator<TupleModule>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_31 = __policy_func<
    unsafe fn(*mut vector<TupleModuleGraphSpec, allocator<TupleModuleGraphSpec>>, *const __policy_storage),
>;

#[cfg(feature = "unittests")]
pub type __policy_func_32 = __policy_func<
    unsafe fn(*mut vector<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>, *const __policy_storage),
>;

#[cfg(feature = "unittests")]
pub type __policy_func_33 =
    __policy_func<unsafe fn(*mut vector<TupleWasmOpcode, allocator<TupleWasmOpcode>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_34 = __policy_func<
    unsafe fn(
        *mut vector<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
        *const __policy_storage,
    ),
>;

#[cfg(feature = "unittests")]
pub type __policy_func_35 = __policy_func<
    unsafe fn(
        *mut vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>,
        *const __policy_storage,
    ),
>;

#[cfg(feature = "unittests")]
pub type __policy_func_36 = __policy_func<
    unsafe fn(
        *mut vector<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>,
        *const __policy_storage,
    ),
>;

#[cfg(feature = "unittests")]
pub type __policy_func_37 =
    __policy_func<unsafe fn(*mut vector<VariantNumType, allocator<VariantNumType>>, *const __policy_storage)>;

pub type __policy_func_38 = __policy_func<unsafe fn(*mut vector<u8, allocator<u8>>, *const __policy_storage)>;

pub type __policy_func_39 = __policy_func<unsafe fn(*mut vector<u32, allocator<u32>>, *const __policy_storage)>;

pub type __policy_func_40 = __policy_func<unsafe fn(*mut vector<u16, allocator<u16>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_41 =
    __policy_func<unsafe fn(*mut vector<DefaultExportKind, allocator<DefaultExportKind>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_42 =
    __policy_func<unsafe fn(*mut vector<DriverActionKind, allocator<DriverActionKind>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_43 =
    __policy_func<unsafe fn(*mut vector<DriverActionSpec, allocator<DriverActionSpec>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_44 =
    __policy_func<unsafe fn(*mut vector<EdgeKind, allocator<EdgeKind>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_45 =
    __policy_func<unsafe fn(*mut vector<EdgeSpec, allocator<EdgeSpec>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_46 =
    __policy_func<unsafe fn(*mut vector<ModuleGraphSpec, allocator<ModuleGraphSpec>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_47 = __policy_func<unsafe fn(*mut vector<OpKind, allocator<OpKind>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_48 =
    __policy_func<unsafe fn(*mut vector<SourceModuleSpec, allocator<SourceModuleSpec>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_49 =
    __policy_func<unsafe fn(*mut vector<StmtSpec, allocator<StmtSpec>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_50 =
    __policy_func<unsafe fn(*mut vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_51 =
    __policy_func<unsafe fn(*mut vector<ThenExportSpec, allocator<ThenExportSpec>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_52 =
    __policy_func<unsafe fn(*mut vector<ThenSettleKind, allocator<ThenSettleKind>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_53 =
    __policy_func<unsafe fn(*mut vector<WrapperKind, allocator<WrapperKind>>, *const __policy_storage)>;

pub type __policy_func_54 = __policy_func<
    unsafe fn(*mut vector<Flags<i32, i32, i32>, allocator<Flags<i32, i32, i32>>>, *const __policy_storage),
>;

#[cfg(feature = "unittests")]
pub type __policy_func_55 =
    __policy_func<unsafe fn(*mut vector<SharedFlag, allocator<SharedFlag>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_56 = __policy_func<unsafe fn(*mut vector<Float32, allocator<Float32>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_57 = __policy_func<unsafe fn(*mut vector<Simd128, allocator<Simd128>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_58 =
    __policy_func<unsafe fn(*mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_59 = __policy_func<
    unsafe fn(*mut vector<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>>, *const __policy_storage),
>;

#[cfg(feature = "unittests")]
pub type __policy_func_60 =
    __policy_func<unsafe fn(*mut vector<Nullability, allocator<Nullability>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_61 =
    __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_62 =
    __policy_func<unsafe fn(*mut vector<ArrayType, allocator<ArrayType>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_63 =
    __policy_func<unsafe fn(*mut vector<FieldType, allocator<FieldType>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_64 =
    __policy_func<unsafe fn(*mut vector<FunctionType, allocator<FunctionType>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_65 = __policy_func<unsafe fn(*mut vector<Module, allocator<Module>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_66 = __policy_func<unsafe fn(*mut vector<NumType, allocator<NumType>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_67 =
    __policy_func<unsafe fn(*mut vector<RecursionGroup, allocator<RecursionGroup>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_68 = __policy_func<unsafe fn(*mut vector<RefType, allocator<RefType>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_69 =
    __policy_func<unsafe fn(*mut vector<StructType, allocator<StructType>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_70 = __policy_func<unsafe fn(*mut vector<SubType, allocator<SubType>>, *const __policy_storage)>;

#[cfg(feature = "unittests")]
pub type __policy_func_71 = __policy_func<unsafe fn(*mut vector<ValType, allocator<ValType>>, *const __policy_storage)>;

#[cfg(feature = "v8")]
pub type __policy_func_72 =
    __policy_func<unsafe fn(*mut result<OwnedRelativeTo, TemporalError>, *const __policy_storage, *mut string_view)>;

#[cfg(feature = "v8")]
pub type __policy_func_73 =
    __policy_func<unsafe fn(*mut result<OwnedRelativeTo, TemporalError>, *const __policy_storage, *mut u16string_view)>;

#[cfg(feature = "unittests")]
pub type __policy_func_74 = __policy_func<
    unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate, *mut Local<v8_object::Object>) -> Maybe<bool>,
>;

#[cfg(feature = "unittests")]
pub type __policy_func_75 = __policy_func<
    unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate, *mut Local<SharedArrayBuffer>) -> Maybe<u32>,
>;

#[cfg(feature = "unittests")]
pub type __policy_func_76 =
    __policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate, u32) -> MaybeLocal<SharedArrayBuffer>>;

#[cfg(feature = "cctest")]
pub type __policy_func_77 =
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, i32) -> Handle_2<NameDictionary>>;

#[cfg(feature = "cctest")]
pub type __policy_func_78 =
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, i32) -> Handle_2<OrderedHashMap>>;

#[cfg(feature = "cctest")]
pub type __policy_func_79 =
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, i32) -> Handle_2<OrderedHashSet>>;

#[cfg(feature = "cctest")]
pub type __policy_func_80 =
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, i32) -> Handle_2<OrderedNameDictionary>>;

#[cfg(feature = "v8")]
pub type __policy_func_81 = __policy_func<
    unsafe fn(*const __policy_storage, *mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>,
>;

#[cfg(feature = "v8")]
pub type __policy_func_82 =
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>;

#[cfg(feature = "v8")]
pub type __policy_func_83 = __policy_func<unsafe fn(*const __policy_storage, *mut Handle_2<Map>) -> MaybeHandle<Map>>;

#[cfg(feature = "builtins")]
pub type __policy_func_84 = __policy_func<unsafe fn(*const __policy_storage, *mut TNode<HeapObject>) -> TNode<BoolT>>;

#[cfg(feature = "v8")]
pub type __policy_func_85 = __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>) -> TNode<Boolean>>;

#[cfg(feature = "builtins")]
pub type __policy_func_86 = __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Float64T>) -> TNode<Float64T>>;

#[cfg(feature = "builtins")]
pub type __policy_func_87 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Float64T>, *mut TNode<Float64T>) -> TNode<Float64T>>;

#[cfg(feature = "builtins")]
pub type __policy_func_88 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Context>, *mut TNode<HeapObject>) -> TNode<HeapObject>>;

#[cfg(feature = "cctest")]
pub type __policy_func_89 = __policy_func<
    unsafe fn(*const __policy_storage, *mut CodeStubAssembler, *mut TNode<IntPtrT>) -> TNode<NameDictionary>,
>;

#[cfg(feature = "builtins")]
pub type __policy_func_90 = __policy_func<unsafe fn(*const __policy_storage, *mut TNode<JSReceiver>) -> TNode<Object>>;

#[cfg(feature = "builtins")]
pub type __policy_func_91 = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut TNode<Smi>,
        *mut TNode<Smi>,
        *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object>,
>;

#[cfg(feature = "cctest")]
pub type __policy_func_92 = __policy_func<
    unsafe fn(*const __policy_storage, *mut CodeStubAssembler, *mut TNode<IntPtrT>) -> TNode<OrderedHashMap>,
>;

#[cfg(feature = "cctest")]
pub type __policy_func_93 = __policy_func<
    unsafe fn(*const __policy_storage, *mut CodeStubAssembler, *mut TNode<IntPtrT>) -> TNode<OrderedHashSet>,
>;

#[cfg(feature = "cctest")]
pub type __policy_func_94 = __policy_func<
    unsafe fn(*const __policy_storage, *mut CodeStubAssembler, *mut TNode<IntPtrT>) -> TNode<OrderedNameDictionary>,
>;

#[cfg(feature = "builtins")]
pub type __policy_func_95 = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut ArrayBuiltinsAssembler,
        *mut TNode<Object>,
        *mut TNode<UintPtrT>,
    ) -> TNode<JSAny>,
>;

#[cfg(feature = "builtins")]
pub type __policy_func_96 = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut TNode<Smi>,
        *mut TypedCodeAssemblerVariable<Smi>,
        *mut CodeAssemblerLabel,
        *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode<Number>,
>;

#[cfg(feature = "v8")]
pub type __policy_func_97 = __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>) -> TNode<Number>>;

#[cfg(feature = "builtins")]
pub type __policy_func_98 =
    __policy_func<unsafe fn(*const __policy_storage) -> TNode<Union<Undefined, FeedbackVector>>>;

#[cfg(feature = "redline")]
pub type __policy_func_99 = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *const i8,
        *const i8,
        f64,
        u32,
        Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>) -> bool>,
    ),
>;

#[cfg(feature = "builtins")]
pub type __policy_func_100 =
    __policy_func<unsafe fn(*const __policy_storage, *const RegExpBuiltinsAssemblerMatches, bool, *mut TNode<BoolT>)>;

pub type __policy_func_101 =
    __policy_func<unsafe fn(*const __policy_storage, i32, *mut span<u8>, *mut span<u8>, *mut string_view)>;

#[cfg(feature = "unittests")]
pub type __policy_func_102 = __policy_func<
    unsafe fn(*const __policy_storage, *mut unique_ptr<IdleTask, default_delete<IdleTask>>, *const SourceLocation),
>;

#[cfg(feature = "unittests")]
pub type __policy_func_103 = __policy_func<
    unsafe fn(*const __policy_storage, *mut unique_ptr<Task, default_delete<Task>>, *const SourceLocation),
>;

#[cfg(feature = "unittests")]
pub type __policy_func_104 = __policy_func<
    unsafe fn(*const __policy_storage, *mut unique_ptr<Task, default_delete<Task>>, f64, *const SourceLocation),
>;

#[cfg(feature = "cctest")]
pub type __policy_func_105 =
    __policy_func<unsafe fn(*const __policy_storage, *mut Local<v8_context::Context>, *mut Local<Message>)>;

#[cfg(feature = "v8")]
pub type __policy_func_106 = __policy_func<unsafe fn(*const __policy_storage, *mut Heap, usize, usize, bool)>;

#[cfg(feature = "builtins")]
pub type __policy_func_107 = __policy_func<
    unsafe fn(*const __policy_storage, *mut TNode<EphemeronHashTable>, *mut TNode<IntPtrT>, *mut TNode<JSAny>),
>;

#[cfg(feature = "builtins")]
pub type __policy_func_108 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<HeapObject>, *mut TNode<IntPtrT>)>;

#[cfg(feature = "builtins")]
pub type __policy_func_109 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Name>, *mut function_3<TNode<Object>>)>;

#[cfg(feature = "builtins")]
pub type __policy_func_110 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<NameDictionary>, *mut TNode<IntPtrT>)>;

#[cfg(feature = "builtins")]
pub type __policy_func_111 = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut TNode<NativeContext>,
        *mut TNode<JSPromise>,
        *mut TNode<JSReceiver>,
        *mut CodeAssemblerLabel,
    ),
>;

#[cfg(feature = "builtins")]
pub type __policy_func_112 = __policy_func<
    unsafe fn(*const __policy_storage, *mut TNode<Object>, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel),
>;

#[cfg(feature = "builtins")]
pub type __policy_func_113 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<OrderedHashMap>, *mut TNode<IntPtrT>)>;

#[cfg(feature = "builtins")]
pub type __policy_func_114 =
    __policy_func<unsafe fn(*const __policy_storage, *mut TNode<OrderedHashSet>, *mut TNode<IntPtrT>)>;

#[cfg(feature = "builtins")]
pub type __policy_func_115 = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut TNode<JSAnyNotSmi>,
        *mut TNode<JSAnyNotSmi>,
        *mut TNode<Map>,
        *mut TNode<Int32T>,
        *mut TNode<IntPtrT>,
        *mut CodeAssemblerLabel,
        *mut CodeAssemblerLabel,
    ),
>;

#[cfg(feature = "builtins")]
pub type __policy_func_116 = __policy_func<
    unsafe fn(
        *const __policy_storage,
        *mut TNode<JSAnyNotSmi>,
        *mut TNode<JSAnyNotSmi>,
        *mut TNode<Map>,
        *mut TNode<Int32T>,
        *mut TNode<Name>,
        *mut CodeAssemblerLabel,
        *mut CodeAssemblerLabel,
    ),
>;

#[cfg(feature = "v8")]
pub type __policy_func_117 = __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>, *mut TNode<Object>)>;

#[cfg(feature = "v8")]
pub type __policy_func_118 =
    __policy_func<unsafe fn(*const __policy_storage, u8, *mut Handle_2<String>, *mut Handle<Object>)>;

#[cfg(feature = "unittests")]
pub type __policy_func_119 =
    __policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut Node, *mut Node, *mut Node)>;

#[cfg(feature = "v8")]
pub type __policy_func_120 =
    __policy_func<unsafe fn(*const __policy_storage, *mut PipelineData, *mut Isolate, *mut Graph, *mut Zone)>;

impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage) -> T> {
    #[inline]
    pub unsafe fn __empty_func_2(p1: Ptr<__policy_storage>) -> T { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_3<_Fun: Copy>(__buf: Ptr<__policy_storage>) -> T
    where
        Ptr<_Fun>: InvokeHashNodeClosure<T, Ptr<_Fun>, 0, (), ()>,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r_2::<_, _, _Fun, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func<_Fun: Copy, U: Copy>(__buf: Ptr<__policy_storage>) -> T
    where
        __invoke_void_return_wrapper<T>: CallWithArgsAndArgs<_Fun, T, Ptr<_Fun>, U>,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r_3::<_, _, U>(func)
    }

    #[inline]
    pub unsafe fn __call_func_4<_Fun: Copy, U: Copy, V: Copy>(__buf: Ptr<__policy_storage>) -> T
    where
        Ptr<_Fun>: InvokeHashNodeClosure<T, Ptr<_Fun>, 0, U, V>,
    {
        let func = (*__buf.__large()).cast::<_Fun>();
        __invoke_r_2::<_, _, _Fun, U, V>(func)
    }

    #[inline]
    pub unsafe fn call_3(&self) -> T { rt::known(self.__func)(self.__buf.p().raw()) }
}

impl<T: Copy, U: Copy> __policy_func<unsafe fn(*const __policy_storage, T) -> U> {
    #[inline]
    pub unsafe fn __empty_func_3<V: Copy>(p1: Ptr<__policy_storage>, p2: V) -> U { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_with_arg_4<_Fun: Copy, V: Copy>(__buf: Ptr<__policy_storage>, __args: V) -> U
    where
        Ptr<_Fun>: InvokeTestBodyClosure<V, U, Ptr<_Fun>, V, 0>,
    {
        let func = (*__buf.__large()).cast::<_Fun>();
        __invoke_r_5::<_, V, _, _, _Fun, 0>(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_with_arg_3<_Fun: Copy, V: Copy, W: Copy, X: Copy, const N: i32>(
        __buf: Ptr<__policy_storage>,
        __args: V,
    ) -> W
    where
        Ptr<_Fun>: InvokeTestBodyClosure<V, W, Ptr<_Fun>, X, N>,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r_5::<_, X, _, _, _Fun, N>(func, __args)
    }

    #[inline]
    pub unsafe fn call_with_arg_4(&self, __args: T) -> U { rt::known(self.__func)(self.__buf.p().raw(), __args) }
}

impl<T: Copy> __policy_func<unsafe fn(*mut T, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func(ret: Ptr<T>, p1: Ptr<__policy_storage>) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn call_2(&self, ret: Ptr<T>) { rt::known(self.__func)(ret.raw(), self.__buf.p().raw()); }
}

impl<T: Copy, U: Copy, V: Copy> __policy_func<unsafe fn(*const __policy_storage, T, U) -> V> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __empty_func_6<W: Copy, X: Copy, Y: Copy>(p1: Ptr<__policy_storage>, p2: Ptr<W>, p3: X) -> Y {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __call_func_with_2_args<_Fun: Copy, W: Copy, X: Copy, Y: Copy, const N: i32>(
        __buf: Ptr<__policy_storage>,
        __args: W,
        __args_2: X,
    ) -> Y
    where
        Ptr<_Fun>: InvokeFn<W, X, Y, Ptr<_Fun>, W, X, N>,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r::<_, W, X, _, _, _, _Fun, N>(func, __args, __args_2)
    }
}

impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage, T)> {
    #[inline]
    pub unsafe fn __empty_func_4<U: Copy>(p1: Ptr<__policy_storage>, p2: U) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_with_arg_2<_Fun: Copy, U: Copy, V: Copy, W: Copy>(__buf: Ptr<__policy_storage>, __args: U)
    where
        Ptr<_Fun>: InvokeHandleReplacementFieldClosure<U, Ptr<_Fun>, V, W>,
    {
        let func = (*__buf.__large()).cast::<_Fun>();
        __invoke_r_void_3::<V, _, _, _Fun, W>(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_with_arg<_Fun: Copy, U: Copy, V: Copy>(__buf: Ptr<__policy_storage>, __args: U)
    where
        Ptr<_Fun>: InvokeHandleReplacementFieldClosure<U, Ptr<_Fun>, V, ()>,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r_void_3::<V, _, _, _Fun, ()>(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_with_arg_closure<U: Copy>(__buf: Ptr<__policy_storage>, __args: Ptr<U>) {}

    #[inline]
    pub unsafe fn call_with_arg(&self, __args: T) { rt::known(self.__func)(self.__buf.p().raw(), __args); }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> __policy_func<unsafe fn(*const __policy_storage, T, *mut U, *mut V, *mut W)> {
    #[inline]
    pub unsafe fn __empty_func_7<X: Copy>(p1: Ptr<__policy_storage>, p2: X, p3: Ptr<U>, p4: Ptr<V>, p5: Ptr<W>) {
        __throw_bad_function_call_2()
    }
}

impl<T: Copy, U: Copy> __policy_func<unsafe fn(*const __policy_storage, T, U)> {
    #[inline]
    pub unsafe fn __empty_func_5<V: Copy, W: Copy>(p1: Ptr<__policy_storage>, p2: V, p3: W) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __call_func_with_2_args_2<_Fun: Copy, V: Copy, W: Copy>(
        __buf: Ptr<__policy_storage>,
        __args: V,
        __args_2: W,
    ) where
        Ptr<_Fun>: InvokeTryEmitInlineSmiCompareClosure<V, W, W>,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r_ref::<_, W, _, _>(func, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_func_with_2_args_3<_Fun: Copy, V: Copy, W: Copy, X: Copy>(
        __buf: Ptr<__policy_storage>,
        __args: V,
        __args_2: W,
    ) where
        Ptr<_Fun>: InvokeTryEmitInlineSmiCompareClosure<V, W, X>,
    {
        let func = (*__buf.__large()).cast::<_Fun>();
        __invoke_r_ref::<_, X, _, _>(func, __args, __args_2);
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, usize, usize)> {
    pub unsafe fn __empty_func_plain_usize_usize(p0: *const __policy_storage, p1: usize, p2: usize) {
        Self::__empty_func_5(Ptr::new(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn new_127() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_usize_usize),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_243(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_usize_usize(&self, __args: usize, __args_2: usize) {
        rt::known(self.__func)(self.__buf.p().raw(), __args, __args_2);
    }
}

impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage, T) -> bool> {
    #[inline]
    pub unsafe fn __call_func_with_arg_fn<U: Copy>(__buf: Ptr<__policy_storage>, __args: U) -> bool
    where
        Option<unsafe fn(T) -> bool>: InvokeTestBodyClosure<U, bool, Ptr<Option<unsafe fn(T) -> bool>>, U, 0>,
    {
        let func = __buf.__small.p().cast::<Option<unsafe fn(T) -> bool>>();
        __invoke_r_5::<_, U, Option<unsafe fn(T) -> bool>, _, Option<unsafe fn(T) -> bool>, 0>(*func, __args)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> __policy_func<unsafe fn(*const __policy_storage, T, U, V) -> W> {
    #[inline]
    pub unsafe fn __call_func_with_3_args<_Fun: Copy, X: Copy, Y: Copy, Z: Copy>(
        __buf: Ptr<__policy_storage>,
        __args: X,
        __args_2: Y,
        __args_3: Z,
    ) -> W
    where
        __invoke_void_return_wrapper<W>: CallWith4Args<_Fun, X, Y, Z, W, Ptr<_Fun>>,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r_4(func, __args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy> __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U> {
    #[inline]
    pub unsafe fn __call_func_ptr<_Fun: Copy>(__buf: Ptr<__policy_storage>, __args: Ptr<T>) -> U
    where
        _Fun: InvokeTestBodyClosure<Ptr<T>, U, Ptr<_Fun>, Ptr<T>, 0>,
    {
        let func = (*__buf.__large()).cast::<_Fun>();
        __invoke_r_5::<_, Ptr<T>, _, _, _Fun, 0>(*func, __args)
    }

    #[inline]
    pub unsafe fn call_with_arg_2(&self, __args: Ptr<T>) -> U {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw())
    }
}

impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage, T, T) -> T> {
    #[inline]
    pub unsafe fn __call_func_with_2_args_4<_Fun: Copy>(__buf: Ptr<__policy_storage>, __args: T, __args_2: T) -> T
    where
        _Fun: InvokeFn<T, T, T, Ptr<_Fun>, T, T, 0>,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r::<_, T, T, _Fun, _, _, _Fun, 0>(*func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn call_with_2_args_2(&self, __args: T, __args_2: T) -> T {
        rt::known(self.__func)(self.__buf.p().raw(), __args, __args_2)
    }
}

impl __policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __call_func_get_keyword_values_from_locale_closure<T: Copy>(
        ret: Ptr<string>,
        __buf: Ptr<__policy_storage>,
        __args: Ptr<i8>,
    ) {
        let func = __buf.__small.p().cast::<GetKeywordValuesFromLocaleClosure<T>>();
        __invoke_r_str(ret, func, __args);
    }
}

impl __policy_func_19 {
    #[inline]
    pub unsafe fn __call_func_12<_Fun: Copy>(ret: Ptr<vector<string, allocator<string>>>, __buf: Ptr<__policy_storage>)
    where
        Ptr<vector<string, allocator<string>>>: InvokeRunSelftestClosure<_Fun, Ptr<_Fun>>,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r_string(ret, func);
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    #[inline]
    pub unsafe fn __call_func_11<_Fun: Copy>(__buf: Ptr<__policy_storage>) -> usize
    where
        _Fun: InvokeHashNodeClosure<usize, Ptr<_Fun>, 0, (), ()>,
    {
        let func = (*__buf.__large()).cast::<_Fun>();
        __invoke_r_2::<_, _, _Fun, (), ()>(*func)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> __policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate, T) -> U> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_func_isolate<_Fun: Copy, V: Copy>(
        __buf: Ptr<__policy_storage>,
        __args: Ptr<v8_isolate::Isolate>,
        __args_2: V,
    ) -> U
    where
        _Fun: InvokeFn<Ptr<v8_isolate::Isolate>, V, U, Ptr<_Fun>, Ptr<v8_isolate::Isolate>, V, 0>,
    {
        let func = (*__buf.__large()).cast::<_Fun>();
        __invoke_r::<_, Ptr<v8_isolate::Isolate>, V, _, _, _, _Fun, 0>(*func, __args, __args_2)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl __policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_func_test_body_closure_policy_storage<_Fun: Copy>(
        __buf: Ptr<__policy_storage>,
        __args: Ptr<v8_isolate::Isolate>,
    ) -> MaybeLocal<v8_object::Object>
    where
        Ptr<_Fun>: InvokeTestBodyClosure<
                Ptr<v8_isolate::Isolate>,
                Local<v8_object::Object>,
                Ptr<_Fun>,
                Ptr<v8_isolate::Isolate>,
                0,
            >,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r_move::<_, _, _, Local<v8_object::Object>, _, _Fun>(func, __args)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_func_test_body_closure_std_function_adaptor<T: Copy>(
        __buf: Ptr<__policy_storage>,
        __args: Ptr<v8_isolate::Isolate>,
    ) -> MaybeLocal<v8_object::Object>
    where
        StdFunctionAdaptor<T>:
            type_traits::CallWithArgs<v8_isolate::Isolate, Local<v8_object::Object>, Ptr<v8_isolate::Isolate>>,
    {
        let func = (*__buf.__large()).cast::<StdFunctionAdaptor<T>>();
        __invoke_r_move::<_, _, _, Local<v8_object::Object>, _, _>(*func, __args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, *const FormattedValue) -> MaybeDirectHandle<T>>
{
    #[inline]
    pub unsafe fn __call_func_fn_formatted_value(
        __buf: Ptr<__policy_storage>,
        __args: Ptr<Isolate>,
        __args_2: Ptr<FormattedValue>,
    ) -> MaybeDirectHandle<T> {
        let func =
            __buf.__small.p().cast::<Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<T>>>();
        __invoke_r_fn(*func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn call_formatted_value(
        &self,
        __args: Ptr<Isolate>,
        __args_2: Ptr<FormattedValue>,
    ) -> MaybeDirectHandle<T> {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw())
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage) -> TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_func_6<_Fun: Copy>(__buf: Ptr<__policy_storage>) -> TNode<T>
    where
        Ptr<_Fun>: InvokeRunPromiseHookClosure,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r_t_node(func)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_func_8<_Fun: Copy>(__buf: Ptr<__policy_storage>) -> TNode<T>
    where
        Ptr<_Fun>: InvokeGenerateAsyncFromSyncIteratorMethodClosure_2,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r_t_node_2(func)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_func_9<_Fun: Copy, U: Copy>(__buf: Ptr<__policy_storage>) -> TNode<T>
    where
        TNode<T>: small_vector::New<TNode<U>, U>,
        Ptr<_Fun>: InvokeGenerateAsyncFromSyncIteratorMethodClosure<U>,
    {
        let func = (*__buf.__large()).cast::<_Fun>();
        __invoke_r_3::<_, _, U>(func)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_func_10<_Fun: Copy>(__buf: Ptr<__policy_storage>) -> TNode<T>
    where
        Ptr<_Fun>: InvokeGenerateObjectToStringImplClosure,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r_t_node_3(func)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_func_allocate_cons_string_closure<_Fun: Copy>(__buf: Ptr<__policy_storage>) -> TNode<Object>
    where
        Ptr<_Fun>: InvokeAllocateConsStringClosure,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r_object(func)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_func_13<_Fun: Copy>(__buf: Ptr<__policy_storage>) -> TNode<Number>
    where
        Ptr<_Fun>: InvokeRunPromiseHookClosure,
    {
        let func = (*__buf.__large()).cast::<_Fun>();
        __invoke_r_t_node(func)
    }
}

#[cfg(feature = "builtins")]
impl __policy_func_96 {
    #[inline]
    pub unsafe fn __call_func_increment_or_decrement_closure<const N: u8, const M: i32>(
        __buf: Ptr<__policy_storage>,
        __args: TNode<Smi>,
        __args_2: Ptr<TypedCodeAssemblerVariable<Smi>>,
        __args_3: Ptr<CodeAssemblerLabel>,
        __args_4: Ptr<TypedCodeAssemblerVariable<Float64T>>,
    ) -> TNode<Number> {
        let func = __buf.__small.p().cast::<UnaryOpAssemblerImplIncrementOrDecrementClosure<N>>();
        __invoke_r_code_assembler_label::<_, M>(func, __args, __args_2, __args_3, __args_4)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    #[inline]
    pub unsafe fn __call_func_5<_Fun: Copy>(__buf: Ptr<__policy_storage>)
    where
        Ptr<_Fun>: type_traits::Invoke<Ptr<_Fun>>,
    {
        let func = (*__buf.__large()).cast::<_Fun>();
        __invoke_r_void::<_, _Fun>(func);
    }

    #[inline]
    pub unsafe fn __call_func_2<_Fun: Copy>(__buf: Ptr<__policy_storage>)
    where
        Ptr<_Fun>: type_traits::Invoke<Ptr<_Fun>>,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r_void::<_, _Fun>(func);
    }

    #[inline]
    pub unsafe fn __call_func_7(__buf: Ptr<__policy_storage>) {}

    #[inline]
    pub unsafe fn __call_func_14<_Fun: Copy>(__buf: Ptr<__policy_storage>)
    where
        _Fun: type_traits::Invoke<Ptr<_Fun>>,
    {
        let func = (*__buf.__large()).cast::<_Fun>();
        __invoke_r_void::<_, _Fun>(*func);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn __call_func_plain_call_once_closure_5(p0: *const __policy_storage) {
        Self::__call_func_2::<CallOnceClosure<rt::c_void>>(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct_from_call_once_closure_2(&self, __f: Ptr<CallOnceClosure<rt::c_void>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_call_once_closure_5);
        self.m().__policy = __policy::__create::<CallOnceClosure<rt::c_void>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CallOnceClosure<rt::c_void>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CallOnceClosure<rt::c_void>>()).cast::<CallOnceClosure<rt::c_void>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_218(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_fn_4(&self) { rt::known(self.__func)(self.__buf.p().raw()); }
}

impl<T: Copy, U: Copy> __policy_func<unsafe fn(*const __policy_storage, *mut T, U, U)> {
    #[inline]
    pub unsafe fn __call_func_with_3_args_3<_Fun: Copy>(
        __buf: Ptr<__policy_storage>,
        __args: Ptr<T>,
        __args_2: U,
        __args_3: U,
    ) where
        Ptr<_Fun>: InvokeFindOrderedHashTableEntryForSmiKeyClosure<Ptr<T>, U, U>,
    {
        let func = (*__buf.__large()).cast::<_Fun>();
        __invoke_r_void_ref(func, __args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn call_move_move(&self, __args: Ptr<T>, __args_2: U, __args_3: U) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2, __args_3);
    }
}

impl<T: Copy, U: Copy, V: Copy> __policy_func<unsafe fn(*const __policy_storage, T, *mut U, *mut V)> {
    #[inline]
    pub unsafe fn __call_func_with_3_args_2<_Fun: Copy, W: Copy, X: Copy, Y: Copy>(
        __buf: Ptr<__policy_storage>,
        __args: W,
        __args_2: X,
        __args_3: Y,
    ) where
        Ptr<_Fun>: InvokeFindOrderedHashTableEntryForSmiKeyClosure<W, X, Y>,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r_void_ref(func, __args, __args_2, __args_3);
    }
}

#[cfg(feature = "builtins")]
impl __policy_func_111 {
    #[inline]
    pub unsafe fn __call_func_native_context<_Fun: Copy>(
        __buf: Ptr<__policy_storage>,
        __args: TNode<NativeContext>,
        __args_2: TNode<JSPromise>,
        __args_3: TNode<JSReceiver>,
        __args_4: Ptr<CodeAssemblerLabel>,
    ) where
        Ptr<_Fun>: InvokeGenerateAsyncFromSyncIteratorPrototypeReturnImplClosure<
                TNode<NativeContext>,
                TNode<JSPromise>,
                TNode<JSReceiver>,
                Ptr<CodeAssemblerLabel>,
                Ptr<_Fun>,
            >,
    {
        let func = (*__buf.__large()).cast::<_Fun>();
        __invoke_r_void_2::<_, _, _, _, _, _Fun>(func, __args, __args_2, __args_3, __args_4);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy>
    __policy_func<
        unsafe fn(
            *const __policy_storage,
            *mut TNode<JSAnyNotSmi>,
            *mut TNode<JSAnyNotSmi>,
            *mut TNode<Map>,
            *mut TNode<Int32T>,
            *mut TNode<T>,
            *mut CodeAssemblerLabel,
            *mut CodeAssemblerLabel,
        ),
    >
{
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_func_js_any_not_smi<_Fun: Copy>(
        __buf: Ptr<__policy_storage>,
        __args: TNode<JSAnyNotSmi>,
        __args_2: TNode<JSAnyNotSmi>,
        __args_3: TNode<Map>,
        __args_4: TNode<Int32T>,
        __args_5: TNode<T>,
        __args_6: Ptr<CodeAssemblerLabel>,
        __args_7: Ptr<CodeAssemblerLabel>,
    ) where
        Ptr<_Fun>: InvokeGenerateGetPropertyImplClosure<T, TNode<T>>,
    {
        let func = __buf.__small.p().cast::<_Fun>();
        __invoke_r_map(func, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_js_any_not_smi(
        &self,
        __args: Ptr<TNode<JSAnyNotSmi>>,
        __args_2: Ptr<TNode<JSAnyNotSmi>>,
        __args_3: Ptr<TNode<Map>>,
        __args_4: Ptr<TNode<Int32T>>,
        __args_5: Ptr<TNode<T>>,
        __args_6: Ptr<CodeAssemblerLabel>,
        __args_7: Ptr<CodeAssemblerLabel>,
    ) {
        rt::known(self.__func)(
            self.__buf.p().raw(),
            __args.raw(),
            __args_2.raw(),
            __args_3.raw(),
            __args_4.raw(),
            __args_5.raw(),
            __args_6.raw(),
            __args_7.raw(),
        );
    }
}

#[cfg(feature = "v8")]
impl
    __policy_func<
        unsafe fn(*const __policy_storage, *mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject),
    >
{
    #[inline]
    pub unsafe fn __call_func_heap_object(
        __buf: Ptr<__policy_storage>,
        __args: TaggedHeapObject,
        __args_2: CompressedObjectSlot,
        __args_3: TaggedHeapObject,
    ) {
    }
}

impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage, *mut T)> {
    #[inline]
    pub unsafe fn __call_func_with_arg_fn_2<U: Copy>(__buf: Ptr<__policy_storage>, __args: Ptr<T>)
    where
        Option<unsafe fn(*mut T)>: InvokeHandleReplacementFieldClosure<Ptr<T>, Ptr<Option<unsafe fn(*mut T)>>, U, ()>,
    {
        let func = __buf.__small.p().cast::<Option<unsafe fn(*mut T)>>();
        __invoke_r_void_3::<U, Option<unsafe fn(*mut T)>, _, Option<unsafe fn(*mut T)>, ()>(*func, __args);
    }

    #[inline]
    pub unsafe fn call(&self, __args: Ptr<T>) { rt::known(self.__func)(self.__buf.p().raw(), __args.raw()); }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const MemoryRegion) -> bool> {
    #[inline]
    pub unsafe fn destroy_10(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl<T: Copy, U: Copy> __policy_func<unsafe fn(T, *const U)> {
    #[inline]
    pub unsafe fn assign_move(&self, __f: Ptr<Self>) -> Ptr<Self>
    where
        Self: Assign,
    {
        <Self as Assign>::assign(self, Ptr::null());
        self.m().__buf = __f.__buf;
        self.m().__func = __f.__func;
        self.m().__policy = __f.__policy;
        __f.m().__policy = __policy::__create_empty_2();
        __f.m().__func = None;
        self.p()
    }
}

impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool> {
    #[inline]
    pub unsafe fn call_5(&self, __args: Ptr<T>) -> bool { rt::known(self.__func)(self.__buf.p().raw(), __args.raw()) }
}

#[cfg(feature = "v8")]
impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage, *mut ostream, *const Graph, *mut T) -> bool> {
    #[inline]
    pub unsafe fn call_graph(&self, __args: Ptr<ostream>, __args_2: Ptr<Graph>, __args_3: Ptr<T>) -> bool {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw(), __args_3.raw())
    }
}

impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage, T, T, *mut bool) -> T> {
    #[inline]
    pub unsafe fn call_move_move_bool(&self, __args: T, __args_2: T, __args_3: Ptr<bool>) -> T {
        rt::known(self.__func)(self.__buf.p().raw(), __args, __args_2, __args_3.raw())
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    __policy_func<unsafe fn(*mut result<T, TemporalError>, *const __policy_storage, *mut basic_string_view<U, V>)>
{
    #[inline]
    pub unsafe fn call_with_arg_3(&self, ret: Ptr<result<T, TemporalError>>, __args: Ptr<basic_string_view<U, V>>) {
        rt::known(self.__func)(ret.raw(), self.__buf.p().raw(), __args.raw());
    }
}

impl<T: Copy, U: Copy, V: Copy> __policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U) -> V> {
    #[inline]
    pub unsafe fn call_move(&self, __args: Ptr<T>, __args_2: Ptr<U>) -> V {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw())
    }
}

impl<T: Copy, U: Copy, V: Copy> __policy_func<unsafe fn(*const __policy_storage, *mut T, U) -> V> {
    #[inline]
    pub unsafe fn call_move_isolate(&self, __args: Ptr<T>, __args_2: U) -> V {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __policy_func<unsafe fn(*const __policy_storage, *mut T, *mut TNode<U>, *mut V) -> TNode<W>>
{
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn call_t_node(&self, __args: Ptr<T>, __args_2: Ptr<TNode<U>>, __args_3: Ptr<V>) -> TNode<W> {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw(), __args_3.raw())
    }
}

impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage) -> *mut T> {
    #[inline]
    pub unsafe fn call_4(&self) -> Ptr<T> { Ptr::new(rt::known(self.__func)(self.__buf.p().raw())) }
}

impl<T: Copy> __policy_func<unsafe fn(*const __policy_storage, *const T)> {
    #[inline]
    pub unsafe fn call_6(&self, __args: Ptr<T>) { rt::known(self.__func)(self.__buf.p().raw(), __args.raw()); }
}

impl<T: Copy, U: Copy> __policy_func<unsafe fn(*const __policy_storage, *const T, U)> {
    #[inline]
    pub unsafe fn call_move_ptr(&self, __args: Ptr<T>, __args_2: U) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2);
    }
}

impl<T: Copy, U: Copy> __policy_func<unsafe fn(*const __policy_storage, *mut T, *const U)> {
    #[inline]
    pub unsafe fn call_7(&self, __args: Ptr<T>, __args_2: Ptr<U>) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw());
    }
}

impl<T: Copy, U: Copy> __policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U)> {
    #[inline]
    pub unsafe fn call_with_2_args(&self, __args: Ptr<T>, __args_2: Ptr<U>) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw());
    }
}

impl<T: Copy, U: Copy, V: Copy> __policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U, *mut V)> {
    #[inline]
    pub unsafe fn call_with_3_args(&self, __args: Ptr<T>, __args_2: Ptr<U>, __args_3: Ptr<V>) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw(), __args_3.raw());
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    __policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U, *mut V, *mut W)>
{
    #[inline]
    pub unsafe fn call_move_move_2(&self, __args: Ptr<T>, __args_2: Ptr<U>, __args_3: Ptr<V>, __args_4: Ptr<W>) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw(), __args_3.raw(), __args_4.raw());
    }
}

impl<T: Copy> __policy_func<T> {
    #[inline]
    pub unsafe fn swap(&self, __f: Ptr<Self>) {
        swap_mut(self.__func.p(), __f.__func.p());
        swap_mut(self.__policy.p(), __f.__policy.p());
        swap_mut(self.__buf.p(), __f.__buf.p());
    }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { !self.__policy.__is_null }
}

#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> bool> as New_3: new() -> Self = Self::new);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const string) -> bool> as New_2: new() -> Self = Self::new_3);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, i32) -> bool> as New_2: new() -> Self = Self::new_4);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> bool> as New_2: new() -> Self = Self::new_5);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, i32) -> i32> as New_2: new() -> Self = Self::new_6);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, isize) -> isize> as New_2: new() -> Self = Self::new_7);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)> as New_4: new() -> Self = Self::new_8);
#[cfg(feature = "benchmarks")]
rt::forward!(__policy_func_11 as New_2: new() -> Self = Self::new_9);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_12 as New: new() -> Self = Self::new_10);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorBool, *const __policy_storage)> as New: new() -> Self = Self::new_11);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_13 as New: new() -> Self = Self::new_12);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_14 as New: new() -> Self = Self::new_13);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_15 as New: new() -> Self = Self::new_14);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorI32Array, *const __policy_storage)> as New: new() -> Self = Self::new_15);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorU8Array16, *const __policy_storage)> as New: new() -> Self = Self::new_16);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSimd128_2, *const __policy_storage)> as New: new() -> Self = Self::new_17);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSimd128_3, *const __policy_storage)> as New: new() -> Self = Self::new_18);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSimd128_4, *const __policy_storage)> as New: new() -> Self = Self::new_19);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_17 as New: new() -> Self = Self::new_20);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorStringPairValue, *const __policy_storage)> as New: new() -> Self = Self::new_21);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_18 as New: new() -> Self = Self::new_22);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_19 as New: new() -> Self = Self::new_23);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_20 as New: new() -> Self = Self::new_24);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_21 as New: new() -> Self = Self::new_25);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_22 as New: new() -> Self = Self::new_26);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_23 as New: new() -> Self = Self::new_27);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_24 as New: new() -> Self = Self::new_28);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_25 as New: new() -> Self = Self::new_29);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_26 as New: new() -> Self = Self::new_30);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_27 as New: new() -> Self = Self::new_31);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_28 as New: new() -> Self = Self::new_32);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_29 as New: new() -> Self = Self::new_33);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_30 as New: new() -> Self = Self::new_34);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_31 as New: new() -> Self = Self::new_35);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_32 as New: new() -> Self = Self::new_36);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorWasmOpcode, *const __policy_storage)> as New: new() -> Self = Self::new_37);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_33 as New: new() -> Self = Self::new_38);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_34 as New: new() -> Self = Self::new_39);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_35 as New: new() -> Self = Self::new_40);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_36 as New: new() -> Self = Self::new_41);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorGenericKind, *const __policy_storage)> as New: new() -> Self = Self::new_42);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorFunctionType, *const __policy_storage)> as New: new() -> Self = Self::new_43);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_37 as New: new() -> Self = Self::new_44);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorValueVector, *const __policy_storage)> as New: new() -> Self = Self::new_45);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)> as New: new() -> Self = Self::new_46);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)> as New: new() -> Self = Self::new_47);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)> as New: new() -> Self = Self::new_48);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorDriverActionSpec, *const __policy_storage)> as New: new() -> Self = Self::new_49);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorEdgeSpec, *const __policy_storage)> as New: new() -> Self = Self::new_50);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSourceModuleSpec, *const __policy_storage)> as New: new() -> Self = Self::new_51);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorStmtSpec, *const __policy_storage)> as New: new() -> Self = Self::new_52);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSyntheticModuleKind, *const __policy_storage)> as New: new() -> Self = Self::new_53);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorFuzzBinopOp, *const __policy_storage)> as New: new() -> Self = Self::new_54);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorFieldType, *const __policy_storage)> as New: new() -> Self = Self::new_55);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorModuleVector, *const __policy_storage)> as New: new() -> Self = Self::new_56);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorRecursionGroup, *const __policy_storage)> as New: new() -> Self = Self::new_57);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSubType, *const __policy_storage)> as New: new() -> Self = Self::new_58);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorValType, *const __policy_storage)> as New: new() -> Self = Self::new_59);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_38 as New: new() -> Self = Self::new_60);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_39 as New: new() -> Self = Self::new_61);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_40 as New: new() -> Self = Self::new_62);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_41 as New: new() -> Self = Self::new_63);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_42 as New: new() -> Self = Self::new_64);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_43 as New: new() -> Self = Self::new_65);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_44 as New: new() -> Self = Self::new_66);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_45 as New: new() -> Self = Self::new_67);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_46 as New: new() -> Self = Self::new_68);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_47 as New: new() -> Self = Self::new_69);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_48 as New: new() -> Self = Self::new_70);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_49 as New: new() -> Self = Self::new_71);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_50 as New: new() -> Self = Self::new_72);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_51 as New: new() -> Self = Self::new_73);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_52 as New: new() -> Self = Self::new_74);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_53 as New: new() -> Self = Self::new_75);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_54 as New: new() -> Self = Self::new_76);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_55 as New: new() -> Self = Self::new_77);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_56 as New: new() -> Self = Self::new_78);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_57 as New: new() -> Self = Self::new_79);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_58 as New: new() -> Self = Self::new_81);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_59 as New: new() -> Self = Self::new_82);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_60 as New: new() -> Self = Self::new_84);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_61 as New: new() -> Self = Self::new_85);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_62 as New: new() -> Self = Self::new_87);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_63 as New: new() -> Self = Self::new_88);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_64 as New: new() -> Self = Self::new_89);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_65 as New: new() -> Self = Self::new_90);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_66 as New: new() -> Self = Self::new_91);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_67 as New: new() -> Self = Self::new_92);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_68 as New: new() -> Self = Self::new_93);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_69 as New: new() -> Self = Self::new_94);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_70 as New: new() -> Self = Self::new_95);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_71 as New: new() -> Self = Self::new_96);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> usize> as New_3: new() -> Self = Self::new_97);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize) -> usize> as New_2: new() -> Self = Self::new_98);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as New_5: new() -> Self = Self::new_99);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_75 as New_5: new() -> Self = Self::new_100);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>> as New_2: new() -> Self = Self::new_101);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_76 as New_5: new() -> Self = Self::new_102);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Float32) -> Float32> as New_2: new() -> Self = Self::new_103);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Float64) -> Float64> as New_2: new() -> Self = Self::new_104);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_83 as New_2: new() -> Self = Self::new_105);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>> as New_3: new() -> Self = Self::new_106);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_85 as New_2: new() -> Self = Self::new_107);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Context>> as New_3: new() -> Self = Self::new_108);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as New_3: new() -> Self = Self::new_109);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as New_3: new() -> Self = Self::new_110);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<TaggedIndex>> as New_3: new() -> Self = Self::new_111);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as New_3: new() -> Self = Self::new_112);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as New_3: new() -> Self = Self::new_113);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_97 as New_2: new() -> Self = Self::new_114);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>> as New_3: new() -> Self = Self::new_115);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node) -> Reduction> as New_2: new() -> Self = Self::new_116);
#[cfg(feature = "benchmarks")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const State)> as New: new() -> Self = Self::new_118);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)> as New: new() -> Self = Self::new_119);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut GCConfig)> as New: new() -> Self = Self::new_120);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64)> as New: new() -> Self = Self::new_121);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_101 as New_6: new() -> Self = Self::new_122);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_103 as New_4: new() -> Self = Self::new_124);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut VariantWasmModuleObject)> as New: new() -> Self = Self::new_125);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize)> as New: new() -> Self = Self::new_126);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize, usize)> as New_4: new() -> Self = Self::new_127);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ModuleCachingInterface)> as New: new() -> Self = Self::new_128);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Code>)> as New: new() -> Self = Self::new_129);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_111 as New_6: new() -> Self = Self::new_130);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)> as New: new() -> Self = Self::new_131);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<RawPtrT>)> as New: new() -> Self = Self::new_132);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func_117 as New_4: new() -> Self = Self::new_133);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)> as New: new() -> Self = Self::new_134);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node)> as New: new() -> Self = Self::new_135);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut Node)> as New_4: new() -> Self = Self::new_136);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_119 as New_6: new() -> Self = Self::new_137);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> as New_4: new() -> Self = Self::new_138);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void> as New_5: new() -> Self = Self::new_139);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> bool> as ConstructProcessCrashClosure<ProcessCrashClosure>: construct(&self, __f: Ptr<ProcessCrashClosure>) = Self::construct_from_process_crash_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const i8) -> bool> as ConstructFn_2<*const i8, Option<unsafe fn(*const i8) -> bool>>: construct(&self, __f: Option<unsafe fn(*const i8) -> bool>) = Self::construct_from_fn);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const FakeComponent) -> bool> as ConstructPickRelatedClosure<PickRelatedClosure<FakeComponent>>: construct(&self, __f: Ptr<PickRelatedClosure<FakeComponent>>) = Self::construct_from_pick_related_closure);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Generator) -> bool> as ConstructPickRelatedClosure<PickRelatedClosure<Generator>>: construct(&self, __f: Ptr<PickRelatedClosure<Generator>>) = Self::construct_from_pick_related_closure_2);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Generator) -> bool> as ConstructPickRelatedClosure<PickGeneratorClosure>: construct(&self, __f: Ptr<PickGeneratorClosure>) = Self::construct_from_pick_generator_closure);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Mutator) -> bool> as ConstructPickRelatedClosure<PickRelatedClosure<Mutator>>: construct(&self, __f: Ptr<PickRelatedClosure<Mutator>>) = Self::construct_from_pick_related_closure_3);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Program) -> bool> as ConstructPickRelatedClosure<PickRelatedClosure<Program>>: construct(&self, __f: Ptr<PickRelatedClosure<Program>>) = Self::construct_from_pick_related_closure_4);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const string) -> bool> as ConstructPickRelatedClosure<RunClosure_2>: construct(&self, __f: Ptr<RunClosure_2>) = Self::construct_from_run_closure);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const string) -> bool> as ConstructPickRelatedClosure<RunClosure_4>: construct(&self, __f: Ptr<RunClosure_4>) = Self::construct_from_run_closure_2);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const string) -> bool> as ConstructPickRelatedClosure<RunClosure_3>: construct(&self, __f: Ptr<RunClosure_3>) = Self::construct_from_run_closure_4);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const string) -> bool> as ConstructPickRelatedClosure<ShellReduceClosure_4>: construct(&self, __f: Ptr<ShellReduceClosure_4>) = Self::construct_from_reduce_closure_3);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const string) -> bool> as ConstructPickRelatedClosure<ShellReduceClosure_3>: construct(&self, __f: Ptr<ShellReduceClosure_3>) = Self::construct_from_reduce_closure_4);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_2 as ConstructPickRelatedClosure<Closure>: construct(&self, __f: Ptr<Closure>) = Self::construct_from_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Flags<i32, i32, i32>) -> bool> as ConstructPickRelatedClosure<ArbitraryFlagsClosure>: construct(&self, __f: Ptr<ArbitraryFlagsClosure>) = Self::construct_from_arbitrary_flags_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Graph) -> bool> as ConstructPickRelatedClosure<RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure>: construct(&self, __f: Ptr<RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure>) = Self::construct_from_test_body_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Graph) -> bool> as ConstructFn_2<*const Graph, Option<unsafe fn(*const Graph) -> bool>>: construct(&self, __f: Option<unsafe fn(*const Graph) -> bool>) = Self::construct_from_fn_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_4 as ConstructAnalyzeClosure<AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>: construct(&self, __f: Ptr<AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>) = Self::construct_from_analyze_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_4 as ConstructAnalyzeClosure<AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer>>: construct(&self, __f: Ptr<AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer>>) = Self::construct_from_analyze_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> bool> as ConstructPickRelatedClosure<ValueSerializerTestWithHostObjectClosure>: construct(&self, __f: Ptr<ValueSerializerTestWithHostObjectClosure>) = Self::construct_from_value_serializer_test_with_host_object_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> bool> as ConstructTestBodyClosureStdFunctionAdaptor_2<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure>>: construct(&self, __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure>>) = Self::construct_from_test_body_closure_std_function_adaptor);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> bool> as ConstructTestBodyClosureStdFunctionAdaptor_2<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>>: construct(&self, __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure>>) = Self::construct_from_test_body_closure_std_function_adaptor_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> bool> as ConstructTestBodyClosureStdFunctionAdaptor_2<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>>: construct(&self, __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure>>) = Self::construct_from_test_body_closure_std_function_adaptor_3);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> bool> as ConstructTestBodyClosureStdFunctionAdaptor_2<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>>: construct(&self, __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure>>) = Self::construct_from_test_body_closure_std_function_adaptor_4);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> bool> as ConstructTestBodyClosureStdFunctionAdaptor_2<ActionAdaptor<function_2<*mut v8_isolate::Isolate>>>: construct(&self, __f: Ptr<ActionAdaptor<function_2<*mut v8_isolate::Isolate>>>) = Self::construct_from_action_adaptor);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_6 as ConstructAnalyzeClosure<DeclaresLocalsClosure>: construct(&self, __f: Ptr<DeclaresLocalsClosure>) = Self::construct_from_declares_locals_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_6 as ConstructAnalyzeClosure<GetVariableInfoClosure>: construct(&self, __f: Ptr<GetVariableInfoClosure>) = Self::construct_from_get_variable_info_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_6 as ConstructAnalyzeClosure<ScopeObjectClosure>: construct(&self, __f: Ptr<ScopeObjectClosure>) = Self::construct_from_scope_object_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, InstanceType) -> bool> as ConstructFn_2<InstanceType, Option<unsafe fn(InstanceType) -> bool>>: construct(&self, __f: Option<unsafe fn(InstanceType) -> bool>) = Self::construct_from_fn_3);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> f64> as ConstructProcessCrashClosure<TestFastApiCallsStringClosure_3>: construct(&self, __f: Ptr<TestFastApiCallsStringClosure_3>) = Self::construct_from_test_fast_api_calls_string_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64> as ConstructAddClosure<AddClosure<64>>: construct(&self, __f: Ptr<AddClosure<64>>) = Self::construct_from_add_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64> as ConstructAddClosure<SubtractClosure<64>>: construct(&self, __f: Ptr<SubtractClosure<64>>) = Self::construct_from_subtract_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64> as ConstructAddClosure<MultiplyClosure<64>>: construct(&self, __f: Ptr<MultiplyClosure<64>>) = Self::construct_from_multiply_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64> as ConstructAddClosure<DivideClosure<64>>: construct(&self, __f: Ptr<DivideClosure<64>>) = Self::construct_from_divide_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64> as ConstructAddClosure<MinClosure<64>>: construct(&self, __f: Ptr<MinClosure<64>>) = Self::construct_from_min_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64> as ConstructAddClosure<MaxClosure<64>>: construct(&self, __f: Ptr<MaxClosure<64>>) = Self::construct_from_max_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64> as ConstructAddClosure<PowerClosure<64>>: construct(&self, __f: Ptr<PowerClosure<64>>) = Self::construct_from_power_closure);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> f32> as ConstructProcessCrashClosure<TestFastApiCallsStringClosure_2>: construct(&self, __f: Ptr<TestFastApiCallsStringClosure_2>) = Self::construct_from_test_fast_api_calls_string_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f32, f32) -> f32> as ConstructAddClosure<AddClosure<32>>: construct(&self, __f: Ptr<AddClosure<32>>) = Self::construct_from_add_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f32, f32) -> f32> as ConstructAddClosure<SubtractClosure<32>>: construct(&self, __f: Ptr<SubtractClosure<32>>) = Self::construct_from_subtract_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f32, f32) -> f32> as ConstructAddClosure<MultiplyClosure<32>>: construct(&self, __f: Ptr<MultiplyClosure<32>>) = Self::construct_from_multiply_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f32, f32) -> f32> as ConstructAddClosure<DivideClosure<32>>: construct(&self, __f: Ptr<DivideClosure<32>>) = Self::construct_from_divide_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f32, f32) -> f32> as ConstructAddClosure<MinClosure<32>>: construct(&self, __f: Ptr<MinClosure<32>>) = Self::construct_from_min_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f32, f32) -> f32> as ConstructAddClosure<MaxClosure<32>>: construct(&self, __f: Ptr<MaxClosure<32>>) = Self::construct_from_max_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f32, f32) -> f32> as ConstructAddClosure<PowerClosure<32>>: construct(&self, __f: Ptr<PowerClosure<32>>) = Self::construct_from_power_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, i32, i32) -> i32> as ConstructFn<Option<unsafe fn(i32, i32) -> i32>>: construct(&self, __f: Option<unsafe fn(i32, i32) -> i32>) = Self::construct_from_fn_5);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_8 as ConstructAnalyzeClosure<RunWasmI32ShrUOnDifferentRegistersClosure>: construct(&self, __f: Ptr<RunWasmI32ShrUOnDifferentRegistersClosure>) = Self::construct_from_run_wasm_i32_shr_u_on_different_registers_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_8 as ConstructAnalyzeClosure<RunWasmI32DivUOnDifferentRegistersClosure>: construct(&self, __f: Ptr<RunWasmI32DivUOnDifferentRegistersClosure>) = Self::construct_from_run_wasm_i32_div_u_on_different_registers_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_8 as ConstructAnalyzeClosure<RunWasmI32RemUOnDifferentRegistersClosure>: construct(&self, __f: Ptr<RunWasmI32RemUOnDifferentRegistersClosure>) = Self::construct_from_run_wasm_i32_rem_u_on_different_registers_closure);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> isize> as ConstructProcessCrashClosure<TestFastApiCallsStringClosure_4>: construct(&self, __f: Ptr<TestFastApiCallsStringClosure_4>) = Self::construct_from_test_fast_api_calls_string_closure_3);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> isize> as ConstructProcessCrashClosure<TestFastApiCallsStringClosure_5>: construct(&self, __f: Ptr<TestFastApiCallsStringClosure_5>) = Self::construct_from_test_fast_api_calls_string_closure_4);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_9 as ConstructAnalyzeClosure<RunWasmI64ShrUOnDifferentRegistersClosure>: construct(&self, __f: Ptr<RunWasmI64ShrUOnDifferentRegistersClosure>) = Self::construct_from_run_wasm_i64_shr_u_on_different_registers_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_9 as ConstructAnalyzeClosure<RunWasmI64DivUOnDifferentRegistersClosure>: construct(&self, __f: Ptr<RunWasmI64DivUOnDifferentRegistersClosure>) = Self::construct_from_run_wasm_i64_div_u_on_different_registers_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_9 as ConstructAnalyzeClosure<RunWasmI64RemUOnDifferentRegistersClosure>: construct(&self, __f: Ptr<RunWasmI64RemUOnDifferentRegistersClosure>) = Self::construct_from_run_wasm_i64_rem_u_on_different_registers_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, i16, i16) -> i16> as ConstructFn<Option<unsafe fn(i16, i16) -> i16>>: construct(&self, __f: Option<unsafe fn(i16, i16) -> i16>) = Self::construct_from_fn_6);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_10 as ConstructPickRelatedClosure<GenerateAsyncGeneratorReturnImplClosure>: construct(&self, __f: Ptr<GenerateAsyncGeneratorReturnImplClosure>) = Self::construct_from_generate_async_generator_return_impl_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)> as ConstructGetKeywordValuesFromLocaleClosure<GetKeywordValuesFromLocaleClosure<Collator>>: construct(&self, __f: Ptr<GetKeywordValuesFromLocaleClosure<Collator>>) = Self::construct_from_get_keyword_values_from_locale_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)> as ConstructGetKeywordValuesFromLocaleClosure<GetKeywordValuesFromLocaleClosure<Calendar>>: construct(&self, __f: Ptr<GetKeywordValuesFromLocaleClosure<Calendar>>) = Self::construct_from_get_keyword_values_from_locale_closure);
#[cfg(feature = "redline")]
rt::forward!(__policy_func_19 as Construct<RunSelftestClosure>: construct(&self, __f: Ptr<RunSelftestClosure>) = Self::construct_from_run_selftest_closure);
#[cfg(feature = "redline")]
rt::forward!(__policy_func_19 as Construct<StartClosure>: construct(&self, __f: Ptr<StartClosure>) = Self::construct_from_start_closure);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> u32> as ConstructProcessCrashClosure<TestFastApiCallsStringClosure>: construct(&self, __f: Ptr<TestFastApiCallsStringClosure>) = Self::construct_from_test_fast_api_calls_string_closure_5);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u32, u32) -> u32> as ConstructFn<plus<u32>>: construct(&self, __f: plus<u32>) = Self::construct_from_u32);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> usize> as ConstructProcessCrashClosure<TestFastApiCallsStringClosure_6>: construct(&self, __f: Ptr<TestFastApiCallsStringClosure_6>) = Self::construct_from_test_fast_api_calls_string_closure_6);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> usize> as ConstructProcessCrashClosure<TestFastApiCallsStringClosure_7>: construct(&self, __f: Ptr<TestFastApiCallsStringClosure_7>) = Self::construct_from_test_fast_api_calls_string_closure_7);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> usize> as ConstructUsize<StdFunctionAdaptor<OnceImpl<i32, usize>>>: construct(&self, __f: Ptr<StdFunctionAdaptor<OnceImpl<i32, usize>>>) = Self::construct_from_usize_once_impl);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> usize> as ConstructUsize<ReturnActionImpl<i32, usize>>: construct(&self, __f: Ptr<ReturnActionImpl<i32, usize>>) = Self::construct_from_usize_impl);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> usize> as ConstructUsize<ActionAdaptor<function_3<usize>>>: construct(&self, __f: Ptr<ActionAdaptor<function_3<usize>>>) = Self::construct_from_action_adaptor_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u16, u16) -> u16> as ConstructFn<plus<u16>>: construct(&self, __f: plus<u16>) = Self::construct_from_u16);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as ConstructAddClosure<ValueSerializerTestWithHostObjectClosure_2>: construct(&self, __f: Ptr<ValueSerializerTestWithHostObjectClosure_2>) = Self::construct_from_value_serializer_test_with_host_object_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as ConstructAddClosure<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure>: construct(&self, __f: Ptr<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure>) = Self::construct_from_test_body_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as ConstructAddClosure<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure>: construct(&self, __f: Ptr<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure>) = Self::construct_from_test_body_closure_3);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as ConstructAddClosure<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure>: construct(&self, __f: Ptr<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure>) = Self::construct_from_test_body_closure_4);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as ConstructAddClosure<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure>: construct(&self, __f: Ptr<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure>) = Self::construct_from_test_body_closure_5);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as ConstructAddClosure<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4>: construct(&self, __f: Ptr<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4>) = Self::construct_from_test_body_closure_6);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as ConstructAddClosure<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2>: construct(&self, __f: Ptr<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_7);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as ConstructAddClosure<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4>: construct(&self, __f: Ptr<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4>) = Self::construct_from_test_body_closure_8);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as ConstructAddClosure<ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure>: construct(&self, __f: Ptr<ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure>) = Self::construct_from_test_body_closure_9);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as ConstructTestBodyClosureStdFunctionAdaptor<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>>: construct(&self, __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure>>) = Self::construct_from_test_body_closure_std_function_adaptor_5);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as ConstructTestBodyClosureStdFunctionAdaptor<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>>: construct(&self, __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2>>) = Self::construct_from_test_body_closure_std_function_adaptor_6);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as ConstructTestBodyClosureStdFunctionAdaptor<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2>>: construct(&self, __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2>>) = Self::construct_from_test_body_closure_std_function_adaptor_7);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as ConstructTestBodyClosureStdFunctionAdaptor<StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure>>: construct(&self, __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure>>) = Self::construct_from_test_body_closure_std_function_adaptor_8);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as ConstructTestBodyClosureStdFunctionAdaptor<ActionAdaptor<function_17>>: construct(&self, __f: Ptr<ActionAdaptor<function_17>>) = Self::construct_from_action_adaptor_3);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_75 as ConstructTestBodyClosureStdFunctionAdaptor<ActionIgnoreArgsU32>: construct(&self, __f: Ptr<ActionIgnoreArgsU32>) = Self::construct_from_u32_impl);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_75 as ConstructTestBodyClosureStdFunctionAdaptor<StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>>: construct(&self, __f: Ptr<StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>>) = Self::construct_from_u32_once_impl);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_75 as ConstructTestBodyClosureStdFunctionAdaptor<ActionAdaptor<function_18>>: construct(&self, __f: Ptr<ActionAdaptor<function_18>>) = Self::construct_from_action_adaptor_4);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>> as ConstructPickRelatedClosure<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2>: construct(&self, __f: Ptr<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2>) = Self::construct_from_test_body_closure_10);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>> as ConstructPickRelatedClosure<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2>: construct(&self, __f: Ptr<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2>) = Self::construct_from_test_body_closure_11);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>> as ConstructPickRelatedClosure<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2>: construct(&self, __f: Ptr<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_12);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>> as ConstructPickRelatedClosure<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2>: construct(&self, __f: Ptr<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_13);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>> as ConstructPickRelatedClosure<ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure>: construct(&self, __f: Ptr<ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure>) = Self::construct_from_test_body_closure_14);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>> as ConstructTestBodyClosureStdFunctionAdaptor_2<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>>: construct(&self, __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2>>) = Self::construct_from_test_body_closure_std_function_adaptor_9);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>> as ConstructTestBodyClosureStdFunctionAdaptor_2<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>>: construct(&self, __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3>>) = Self::construct_from_test_body_closure_std_function_adaptor_10);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>> as ConstructTestBodyClosureStdFunctionAdaptor_2<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3>>: construct(&self, __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3>>) = Self::construct_from_test_body_closure_std_function_adaptor_11);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>> as ConstructTestBodyClosureStdFunctionAdaptor_2<StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2>>: construct(&self, __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2>>) = Self::construct_from_test_body_closure_std_function_adaptor_12);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>> as ConstructTestBodyClosureStdFunctionAdaptor_2<ActionAdaptor<function_2<*mut v8_isolate::Isolate, MaybeLocal<v8_object::Object>>>>: construct(&self, __f: Ptr<ActionAdaptor<function_2<*mut v8_isolate::Isolate, MaybeLocal<v8_object::Object>>>>) = Self::construct_from_action_adaptor_5);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_76 as ConstructTestBodyClosureStdFunctionAdaptor<ActionIgnoreArgsSharedArrayBuffer>: construct(&self, __f: Ptr<ActionIgnoreArgsSharedArrayBuffer>) = Self::construct_from_shared_array_buffer);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_76 as ConstructTestBodyClosureStdFunctionAdaptor<StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>: construct(&self, __f: Ptr<StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>>) = Self::construct_from_test_body_closure_std_function_adaptor_13);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_76 as ConstructTestBodyClosureStdFunctionAdaptor<ActionAdaptor_2>: construct(&self, __f: Ptr<ActionAdaptor_2>) = Self::construct_from_action_adaptor_6);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> MaybeLocal<Value>> as ConstructFn_3<Option<unsafe fn() -> MaybeLocal<Value>>, Option<unsafe fn() -> MaybeLocal<Value>>>: construct(&self, __f: Option<unsafe fn() -> MaybeLocal<Value>>) = Self::construct_from_fn_7);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_81 as ConstructFn<Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>>: construct(&self, __f: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>) = Self::construct_from_fn_8);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_82 as ConstructFn<Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>>: construct(&self, __f: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>) = Self::construct_from_fn_9);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<BoolT>> as ConstructProcessCrashClosure<LogicalAnyClosureBoolT>: construct(&self, __f: Ptr<LogicalAnyClosureBoolT>) = Self::construct_from_logical_any_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<BoolT>> as ConstructProcessCrashClosure<LogicalAnyClosure>: construct(&self, __f: Ptr<LogicalAnyClosure>) = Self::construct_from_logical_any_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<BoolT>> as ConstructProcessCrashClosure<LogicalAnyClosureTestBodyClosure>: construct(&self, __f: Ptr<LogicalAnyClosureTestBodyClosure>) = Self::construct_from_logical_any_closure_3);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>> as ConstructProcessCrashClosure<SelectConstantClosure<Boolean>>: construct(&self, __f: Ptr<SelectConstantClosure<Boolean>>) = Self::construct_from_select_constant_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>> as ConstructProcessCrashClosure<SelectConstantClosure_2<Boolean>>: construct(&self, __f: Ptr<SelectConstantClosure_2<Boolean>>) = Self::construct_from_select_constant_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_85 as ConstructPickRelatedClosure<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2>: construct(&self, __f: Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2>) = Self::construct_from_reduce_array_prototype_reduce_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_85 as ConstructPickRelatedClosure<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4>: construct(&self, __f: Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4>) = Self::construct_from_reduce_array_prototype_reduce_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_85 as ConstructPickRelatedClosure<JSCallReducerAssemblerForZeroUntilClosure>: construct(&self, __f: Ptr<JSCallReducerAssemblerForZeroUntilClosure>) = Self::construct_from_for_zero_until_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_85 as ConstructPickRelatedClosure<JSCallReducerAssemblerFor1ZeroUntilClosure>: construct(&self, __f: Ptr<JSCallReducerAssemblerFor1ZeroUntilClosure>) = Self::construct_from_for1_zero_until_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Context>> as ConstructProcessCrashClosure<AccessorAssemblerLazyLoadICParametersClosure_2>: construct(&self, __f: Ptr<AccessorAssemblerLazyLoadICParametersClosure_2>) = Self::construct_from_lazy_load_ic_parameters_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<FixedArray>> as ConstructProcessCrashClosure<CopyToFixedArrayWithHolesClosure>: construct(&self, __f: Ptr<CopyToFixedArrayWithHolesClosure>) = Self::construct_from_copy_to_fixed_array_with_holes_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_86 as ConstructPickRelatedClosure<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }>>: construct(&self, __f: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Increment as u8 }>>) = Self::construct_from_increment_or_decrement_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_86 as ConstructPickRelatedClosure<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }>>: construct(&self, __f: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<{ Operation::Decrement as u8 }>>) = Self::construct_from_increment_or_decrement_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_87 as ConstructAddClosure<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2>: construct(&self, __f: Ptr<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2>) = Self::construct_from_generate_subtract_with_feedback_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_87 as ConstructAddClosure<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2>: construct(&self, __f: Ptr<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2>) = Self::construct_from_generate_multiply_with_feedback_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_87 as ConstructAddClosure<BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2>: construct(&self, __f: Ptr<BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2>) = Self::construct_from_generate_divide_with_feedback_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_87 as ConstructAddClosure<BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2>: construct(&self, __f: Ptr<BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2>) = Self::construct_from_generate_modulus_with_feedback_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_87 as ConstructAddClosure<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2>: construct(&self, __f: Ptr<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2>) = Self::construct_from_generate_exponentiate_with_feedback_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<RunPromiseHookClosure>: construct(&self, __f: Ptr<RunPromiseHookClosure>) = Self::construct_from_run_promise_hook_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure>: construct(&self, __f: Ptr<GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure>) = Self::construct_from_generate_add_lhs_is_string_constant_internalize_trampoline_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure>: construct(&self, __f: Ptr<GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure>) = Self::construct_from_generate_add_rhs_is_string_constant_internalize_trampoline_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure>: construct(&self, __f: Ptr<GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure>) = Self::construct_from_generate_add_lhs_is_string_constant_internalize_with_feedback_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure>: construct(&self, __f: Ptr<GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure>) = Self::construct_from_generate_add_rhs_is_string_constant_internalize_with_feedback_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure>: construct(&self, __f: Ptr<GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure>) = Self::construct_from_generate_add_lhs_is_string_constant_internalize_baseline_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure>: construct(&self, __f: Ptr<GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure>) = Self::construct_from_generate_add_rhs_is_string_constant_internalize_baseline_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<CodeStubAssemblerLoadFastPropertiesClosure>: construct(&self, __f: Ptr<CodeStubAssemblerLoadFastPropertiesClosure>) = Self::construct_from_load_fast_properties_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<CodeStubAssemblerLoadFastPropertiesClosure_2>: construct(&self, __f: Ptr<CodeStubAssemblerLoadFastPropertiesClosure_2>) = Self::construct_from_load_fast_properties_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2>: construct(&self, __f: Ptr<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2>) = Self::construct_from_is_prototype_typed_array_prototype_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure>: construct(&self, __f: Ptr<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure>) = Self::construct_from_is_prototype_typed_array_prototype_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<HandleStoreFieldAndReturnClosure>: construct(&self, __f: Ptr<HandleStoreFieldAndReturnClosure>) = Self::construct_from_handle_store_field_and_return_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<StoreICFrequentHandlerClosure>: construct(&self, __f: Ptr<StoreICFrequentHandlerClosure>) = Self::construct_from_store_ic_frequent_handler_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<LoadICFieldClosure>: construct(&self, __f: Ptr<LoadICFieldClosure>) = Self::construct_from_load_ic_field_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<HandleLoadFieldClosure>: construct(&self, __f: Ptr<HandleLoadFieldClosure>) = Self::construct_from_handle_load_field_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as ConstructProcessCrashClosure<BinaryOpWithFeedbackWithoutDispatchClosure>: construct(&self, __f: Ptr<BinaryOpWithFeedbackWithoutDispatchClosure>) = Self::construct_from_binary_op_with_feedback_without_dispatch_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_88 as ConstructAddClosure<NegateClosure>: construct(&self, __f: Ptr<NegateClosure>) = Self::construct_from_negate_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_88 as ConstructAddClosure<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }>>: construct(&self, __f: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Increment as u8 }>>) = Self::construct_from_increment_or_decrement_closure_3);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_88 as ConstructAddClosure<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }>>: construct(&self, __f: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<{ Operation::Decrement as u8 }>>) = Self::construct_from_increment_or_decrement_closure_4);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Int32T>> as ConstructProcessCrashClosure<SelectConstantClosure<Int32T>>: construct(&self, __f: Ptr<SelectConstantClosure<Int32T>>) = Self::construct_from_select_constant_closure_3);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Int32T>> as ConstructProcessCrashClosure<SelectConstantClosure_2<Int32T>>: construct(&self, __f: Ptr<SelectConstantClosure_2<Int32T>>) = Self::construct_from_select_constant_closure_4);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<IntPtrT>> as ConstructProcessCrashClosure<SelectConstantClosure<IntPtrT>>: construct(&self, __f: Ptr<SelectConstantClosure<IntPtrT>>) = Self::construct_from_select_constant_closure_5);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<IntPtrT>> as ConstructProcessCrashClosure<SelectConstantClosure_2<IntPtrT>>: construct(&self, __f: Ptr<SelectConstantClosure_2<IntPtrT>>) = Self::construct_from_select_constant_closure_6);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Name>> as ConstructProcessCrashClosure<GenerateImplClosure>: construct(&self, __f: Ptr<GenerateImplClosure>) = Self::construct_from_generate_impl_closure);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func_89 as ConstructAddClosure<TestAllocateNameDictionaryClosure>: construct(&self, __f: Ptr<TestAllocateNameDictionaryClosure>) = Self::construct_from_test_allocate_name_dictionary_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3>: construct(&self, __f: Ptr<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3>) = Self::construct_from_generate_async_from_sync_iterator_method_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2>: construct(&self, __f: Ptr<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2>) = Self::construct_from_generate_async_from_sync_iterator_method_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<LoadAndNormalizeFixedArrayElementClosure>: construct(&self, __f: Ptr<LoadAndNormalizeFixedArrayElementClosure>) = Self::construct_from_load_and_normalize_fixed_array_element_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<RegExpBuiltinsAssemblerRegExpInitializeClosure_3>: construct(&self, __f: Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure_3>) = Self::construct_from_regexp_initialize_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<RegExpBuiltinsAssemblerRegExpInitializeClosure>: construct(&self, __f: Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure>) = Self::construct_from_regexp_initialize_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<RegExpBuiltinsAssemblerRegExpInitializeClosure_4>: construct(&self, __f: Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure_4>) = Self::construct_from_regexp_initialize_closure_3);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>: construct(&self, __f: Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>) = Self::construct_from_regexp_initialize_closure_4);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<AllocateConsStringClosure>: construct(&self, __f: Ptr<AllocateConsStringClosure>) = Self::construct_from_allocate_cons_string_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<AllocateConsStringClosure_2>: construct(&self, __f: Ptr<AllocateConsStringClosure_2>) = Self::construct_from_allocate_cons_string_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<CodeStubAssemblerLoadMapBackPointerClosure>: construct(&self, __f: Ptr<CodeStubAssemblerLoadMapBackPointerClosure>) = Self::construct_from_load_map_back_pointer_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<CodeStubAssemblerLoadMapBackPointerClosure_2>: construct(&self, __f: Ptr<CodeStubAssemblerLoadMapBackPointerClosure_2>) = Self::construct_from_load_map_back_pointer_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure>: construct(&self, __f: Ptr<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure>) = Self::construct_from_get_function_context_slot_initial_value_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2>: construct(&self, __f: Ptr<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2>) = Self::construct_from_get_function_context_slot_initial_value_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<SelectConstantClosure<Object>>: construct(&self, __f: Ptr<SelectConstantClosure<Object>>) = Self::construct_from_select_constant_closure_7);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<SelectConstantClosure_2<Object>>: construct(&self, __f: Ptr<SelectConstantClosure_2<Object>>) = Self::construct_from_select_constant_closure_8);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<JSTypedLoweringReduceJSLoadContextClosure>: construct(&self, __f: Ptr<JSTypedLoweringReduceJSLoadContextClosure>) = Self::construct_from_reduce_js_load_context_closure);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<JSTypedLoweringReduceJSLoadContextClosure_2>: construct(&self, __f: Ptr<JSTypedLoweringReduceJSLoadContextClosure_2>) = Self::construct_from_reduce_js_load_context_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructProcessCrashClosure<AccessorAssemblerLazyLoadICParametersClosure_3>: construct(&self, __f: Ptr<AccessorAssemblerLazyLoadICParametersClosure_3>) = Self::construct_from_lazy_load_ic_parameters_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as ConstructFn_3<Ptr<function_3<TNode<Name>>>, function_3<TNode<Name>>>: construct(&self, __f: Ptr<function_3<TNode<Name>>>) = Self::construct_from_fn_function);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_90 as ConstructPickRelatedClosure<GenerateAsyncFromSyncIteratorPrototypeNextImplClosure>: construct(&self, __f: Ptr<GenerateAsyncFromSyncIteratorPrototypeNextImplClosure>) = Self::construct_from_generate_async_from_sync_iterator_prototype_next_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_90 as ConstructPickRelatedClosure<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>: construct(&self, __f: Ptr<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>) = Self::construct_from_generate_async_from_sync_iterator_method_closure_3);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_91 as ConstructAnalyzeClosure<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure>: construct(&self, __f: Ptr<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure>) = Self::construct_from_generate_subtract_with_feedback_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_91 as ConstructAnalyzeClosure<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure>: construct(&self, __f: Ptr<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure>) = Self::construct_from_generate_multiply_with_feedback_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_91 as ConstructAnalyzeClosure<BinaryOpAssemblerGenerateDivideWithFeedbackClosure>: construct(&self, __f: Ptr<BinaryOpAssemblerGenerateDivideWithFeedbackClosure>) = Self::construct_from_generate_divide_with_feedback_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_91 as ConstructAnalyzeClosure<BinaryOpAssemblerGenerateModulusWithFeedbackClosure>: construct(&self, __f: Ptr<BinaryOpAssemblerGenerateModulusWithFeedbackClosure>) = Self::construct_from_generate_modulus_with_feedback_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_91 as ConstructAnalyzeClosure<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure>: construct(&self, __f: Ptr<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure>) = Self::construct_from_generate_exponentiate_with_feedback_closure_2);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func_92 as ConstructAddClosure<TestAllocateOrderedHashMapClosure>: construct(&self, __f: Ptr<TestAllocateOrderedHashMapClosure>) = Self::construct_from_test_allocate_ordered_hash_map_closure);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func_93 as ConstructAddClosure<TestAllocateOrderedHashSetClosure>: construct(&self, __f: Ptr<TestAllocateOrderedHashSetClosure>) = Self::construct_from_test_allocate_ordered_hash_set_closure);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func_94 as ConstructAddClosure<TestAllocateOrderedNameDictionaryClosure>: construct(&self, __f: Ptr<TestAllocateOrderedNameDictionaryClosure>) = Self::construct_from_test_allocate_ordered_name_dictionary_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Smi>> as ConstructProcessCrashClosure<SelectConstantClosure<Smi>>: construct(&self, __f: Ptr<SelectConstantClosure<Smi>>) = Self::construct_from_select_constant_closure_9);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Smi>> as ConstructProcessCrashClosure<SelectConstantClosure_2<Smi>>: construct(&self, __f: Ptr<SelectConstantClosure_2<Smi>>) = Self::construct_from_select_constant_closure_10);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as ConstructProcessCrashClosure<ObjectToStringAssemblerGenerateObjectToStringImplClosure>: construct(&self, __f: Ptr<ObjectToStringAssemblerGenerateObjectToStringImplClosure>) = Self::construct_from_generate_object_to_string_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as ConstructProcessCrashClosure<ObjectToStringAssemblerGenerateObjectToStringImplClosure_2>: construct(&self, __f: Ptr<ObjectToStringAssemblerGenerateObjectToStringImplClosure_2>) = Self::construct_from_generate_object_to_string_impl_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as ConstructProcessCrashClosure<ObjectToStringAssemblerGenerateObjectToStringImplClosure_3>: construct(&self, __f: Ptr<ObjectToStringAssemblerGenerateObjectToStringImplClosure_3>) = Self::construct_from_generate_object_to_string_impl_closure_3);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<TaggedIndex>> as ConstructProcessCrashClosure<AccessorAssemblerLazyLoadICParametersClosure>: construct(&self, __f: Ptr<AccessorAssemblerLazyLoadICParametersClosure>) = Self::construct_from_lazy_load_ic_parameters_closure_3);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Uint32T>> as ConstructProcessCrashClosure<SelectConstantClosure<Uint32T>>: construct(&self, __f: Ptr<SelectConstantClosure<Uint32T>>) = Self::construct_from_select_constant_closure_11);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Uint32T>> as ConstructProcessCrashClosure<SelectConstantClosure_2<Uint32T>>: construct(&self, __f: Ptr<SelectConstantClosure_2<Uint32T>>) = Self::construct_from_select_constant_closure_12);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as ConstructProcessCrashClosure<SelectConstantClosure<UintPtrT>>: construct(&self, __f: Ptr<SelectConstantClosure<UintPtrT>>) = Self::construct_from_select_constant_closure_13);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as ConstructProcessCrashClosure<SelectConstantClosure_2<UintPtrT>>: construct(&self, __f: Ptr<SelectConstantClosure_2<UintPtrT>>) = Self::construct_from_select_constant_closure_14);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<JSAny>> as ConstructProcessCrashClosure<CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>>: construct(&self, __f: Ptr<CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>>) = Self::construct_from_call_receiver_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<JSAny>> as ConstructProcessCrashClosure<CallReceiverClosure<CallTrampolineBaselineDescriptor>>: construct(&self, __f: Ptr<CallReceiverClosure<CallTrampolineBaselineDescriptor>>) = Self::construct_from_call_receiver_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<JSAny>> as ConstructProcessCrashClosure<GetResultValueForHoleClosure>: construct(&self, __f: Ptr<GetResultValueForHoleClosure>) = Self::construct_from_get_result_value_for_hole_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<JSAny>> as ConstructProcessCrashClosure<CallIteratorNextClosure>: construct(&self, __f: Ptr<CallIteratorNextClosure>) = Self::construct_from_call_iterator_next_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<JSAny>> as ConstructProcessCrashClosure<ForOfNextHelperClosure>: construct(&self, __f: Ptr<ForOfNextHelperClosure>) = Self::construct_from_for_of_next_helper_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<JSAny>> as ConstructProcessCrashClosure<CallJSWithSpreadAndDispatchClosure>: construct(&self, __f: Ptr<CallJSWithSpreadAndDispatchClosure>) = Self::construct_from_call_js_with_spread_and_dispatch_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_95 as ConstructAnalyzeClosure<rt::MemberFn>: construct(&self, __f: Ptr<rt::MemberFn>) = Self::construct_from_member);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as ConstructProcessCrashClosure<CodeStubAssemblerToNumberInlineClosure_2>: construct(&self, __f: Ptr<CodeStubAssemblerToNumberInlineClosure_2>) = Self::construct_from_to_number_inline_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as ConstructProcessCrashClosure<CodeStubAssemblerToNumberInlineClosure>: construct(&self, __f: Ptr<CodeStubAssemblerToNumberInlineClosure>) = Self::construct_from_to_number_inline_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as ConstructProcessCrashClosure<CodeStubAssemblerToLengthInlineClosure>: construct(&self, __f: Ptr<CodeStubAssemblerToLengthInlineClosure>) = Self::construct_from_to_length_inline_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as ConstructProcessCrashClosure<CodeStubAssemblerToLengthInlineClosure_2>: construct(&self, __f: Ptr<CodeStubAssemblerToLengthInlineClosure_2>) = Self::construct_from_to_length_inline_closure_2);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as ConstructProcessCrashClosure<ReduceStringPrototypeSubstringClosure>: construct(&self, __f: Ptr<ReduceStringPrototypeSubstringClosure>) = Self::construct_from_reduce_string_prototype_substring_closure);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as ConstructProcessCrashClosure<ReduceStringPrototypeSliceClosure>: construct(&self, __f: Ptr<ReduceStringPrototypeSliceClosure>) = Self::construct_from_reduce_string_prototype_slice_closure);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as ConstructProcessCrashClosure<ReduceArrayPrototypeIndexOfIncludesClosure>: construct(&self, __f: Ptr<ReduceArrayPrototypeIndexOfIncludesClosure>) = Self::construct_from_reduce_array_prototype_index_of_includes_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_96 as ConstructIncrementOrDecrementClosure<{ Operation::Decrement as u8 }, UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Decrement as u8 }>>: construct(&self, __f: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Decrement as u8 }>>) = Self::construct_from_increment_or_decrement_closure_6);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_96 as ConstructIncrementOrDecrementClosure<{ Operation::Increment as u8 }, UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Increment as u8 }>>: construct(&self, __f: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure<{ Operation::Increment as u8 }>>) = Self::construct_from_increment_or_decrement_closure_5);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_97 as ConstructPickRelatedClosure<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure>: construct(&self, __f: Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure>) = Self::construct_from_reduce_array_prototype_reduce_closure_3);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_97 as ConstructPickRelatedClosure<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3>: construct(&self, __f: Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3>) = Self::construct_from_reduce_array_prototype_reduce_closure_4);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_97 as ConstructPickRelatedClosure<JSCallReducerAssemblerForZeroUntilClosure_2>: construct(&self, __f: Ptr<JSCallReducerAssemblerForZeroUntilClosure_2>) = Self::construct_from_for_zero_until_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_97 as ConstructPickRelatedClosure<JSCallReducerAssemblerFor1ZeroUntilClosure_2>: construct(&self, __f: Ptr<JSCallReducerAssemblerFor1ZeroUntilClosure_2>) = Self::construct_from_for1_zero_until_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_98 as ConstructProcessCrashClosure<GenerateConstructWithSpreadBaselineImplClosure>: construct(&self, __f: Ptr<GenerateConstructWithSpreadBaselineImplClosure>) = Self::construct_from_generate_construct_with_spread_baseline_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_98 as ConstructProcessCrashClosure<GenerateConstructWithSpreadWithFeedbackImplClosure>: construct(&self, __f: Ptr<GenerateConstructWithSpreadWithFeedbackImplClosure>) = Self::construct_from_generate_construct_with_spread_with_feedback_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_98 as ConstructProcessCrashClosure<GenerateConstructForwardAllArgsBaselineImplClosure>: construct(&self, __f: Ptr<GenerateConstructForwardAllArgsBaselineImplClosure>) = Self::construct_from_generate_construct_forward_all_args_baseline_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_98 as ConstructProcessCrashClosure<GenerateConstructForwardAllArgsWithFeedbackImplClosure>: construct(&self, __f: Ptr<GenerateConstructForwardAllArgsWithFeedbackImplClosure>) = Self::construct_from_generate_construct_forward_all_args_with_feedback_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_98 as ConstructProcessCrashClosure<GenerateConstructBaselineImplClosure>: construct(&self, __f: Ptr<GenerateConstructBaselineImplClosure>) = Self::construct_from_generate_construct_baseline_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_98 as ConstructProcessCrashClosure<GenerateConstructWithFeedbackImplClosure>: construct(&self, __f: Ptr<GenerateConstructWithFeedbackImplClosure>) = Self::construct_from_generate_construct_with_feedback_impl_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor> as ConstructPickRelatedClosure<NewCSLinkageCodeStubBuiltinCompilationJobClosure>: construct(&self, __f: Ptr<NewCSLinkageCodeStubBuiltinCompilationJobClosure>) = Self::construct_from_new_cs_linkage_code_stub_builtin_compilation_job_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor> as ConstructPickRelatedClosure<NewJSLinkageCodeStubBuiltinCompilationJobClosure>: construct(&self, __f: Ptr<NewJSLinkageCodeStubBuiltinCompilationJobClosure>) = Self::construct_from_new_js_linkage_code_stub_builtin_compilation_job_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor> as ConstructPickRelatedClosure<NewBytecodeHandlerCompilationJobClosure>: construct(&self, __f: Ptr<NewBytecodeHandlerCompilationJobClosure>) = Self::construct_from_new_bytecode_handler_compilation_job_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor> as ConstructPickRelatedClosure<NewBytecodeHandlerCompilationJobTSAClosure>: construct(&self, __f: Ptr<NewBytecodeHandlerCompilationJobTSAClosure>) = Self::construct_from_new_bytecode_handler_compilation_job_tsa_closure);
#[cfg(feature = "tests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor> as ConstructPickRelatedClosure<CodeAssemblerTesterClosure>: construct(&self, __f: Ptr<CodeAssemblerTesterClosure>) = Self::construct_from_code_assembler_tester_closure);
#[cfg(feature = "tests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor> as ConstructPickRelatedClosure<CodeAssemblerTesterClosure_2>: construct(&self, __f: Ptr<CodeAssemblerTesterClosure_2>) = Self::construct_from_code_assembler_tester_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor> as ConstructPickRelatedClosure<CodeAssemblerTesterClosure_3>: construct(&self, __f: Ptr<CodeAssemblerTesterClosure_3>) = Self::construct_from_code_assembler_tester_closure_3);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Node, *const ObservableNodeState) -> i32> as ConstructAddClosure<TestSloppyEqualityFactoryOperatorChangeClosure_2>: construct(&self, __f: Ptr<TestSloppyEqualityFactoryOperatorChangeClosure_2>) = Self::construct_from_operator_change_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node) -> Reduction> as ConstructTestBodyClosureStdFunctionAdaptor_2<StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>>: construct(&self, __f: Ptr<StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>>) = Self::construct_from_reduction);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node) -> Reduction> as ConstructTestBodyClosureStdFunctionAdaptor_2<ActionAdaptor<function_2<*mut Node, Reduction>>>: construct(&self, __f: Ptr<ActionAdaptor<function_2<*mut Node, Reduction>>>) = Self::construct_from_action_adaptor_7);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> Type> as ConstructPickRelatedClosure<TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer>>: construct(&self, __f: Ptr<TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer>>) = Self::construct_from_refine_types_after_branch_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> Type> as ConstructPickRelatedClosure<TypeInferenceReducerRefineTypesAfterBranchClosure_2<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>: construct(&self, __f: Ptr<TypeInferenceReducerRefineTypesAfterBranchClosure_2<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>) = Self::construct_from_refine_types_after_branch_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructProcessCrashClosure<TaggedToWord32OrBigIntImplClosure>: construct(&self, __f: Ptr<TaggedToWord32OrBigIntImplClosure>) = Self::construct_from_tagged_to_word32_or_bigint_impl_closure);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructProcessCrashClosure<ReduceNewArrayClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>: construct(&self, __f: Ptr<ReduceNewArrayClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>) = Self::construct_from_reduce_new_array_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructProcessCrashClosure<ReduceNewArrayClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer>>: construct(&self, __f: Ptr<ReduceNewArrayClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer>>) = Self::construct_from_reduce_new_array_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructProcessCrashClosure<ReduceDoubleArrayMinMaxClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer>>: construct(&self, __f: Ptr<ReduceDoubleArrayMinMaxClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer>>) = Self::construct_from_reduce_double_array_min_max_closure);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructProcessCrashClosure<ReduceDoubleArrayMinMaxClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>: construct(&self, __f: Ptr<ReduceDoubleArrayMinMaxClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>) = Self::construct_from_reduce_double_array_min_max_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructProcessCrashClosure<MachineLoweringReducerCreateSubstringClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer>>: construct(&self, __f: Ptr<MachineLoweringReducerCreateSubstringClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer>>) = Self::construct_from_create_substring_closure);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructProcessCrashClosure<MachineLoweringReducerCreateSubstringClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>: construct(&self, __f: Ptr<MachineLoweringReducerCreateSubstringClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>) = Self::construct_from_create_substring_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructProcessCrashClosure<MachineLoweringReducerCreateSubstringClosure_2<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer>>: construct(&self, __f: Ptr<MachineLoweringReducerCreateSubstringClosure_2<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer>>) = Self::construct_from_create_substring_closure_3);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructProcessCrashClosure<MachineLoweringReducerCreateSubstringClosure_2<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>: construct(&self, __f: Ptr<MachineLoweringReducerCreateSubstringClosure_2<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>) = Self::construct_from_create_substring_closure_4);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructProcessCrashClosure<ReduceStringLocaleCompareIntlClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer>>: construct(&self, __f: Ptr<ReduceStringLocaleCompareIntlClosure<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>, AssemblerMachineLoweringReducer>>) = Self::construct_from_reduce_string_locale_compare_intl_closure);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructProcessCrashClosure<ReduceStringLocaleCompareIntlClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>: construct(&self, __f: Ptr<ReduceStringLocaleCompareIntlClosure<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>) = Self::construct_from_reduce_string_locale_compare_intl_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructProcessCrashClosure<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>: construct(&self, __f: Ptr<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>) = Self::construct_from_test_body_closure_15);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructProcessCrashClosure<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>: construct(&self, __f: Ptr<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>) = Self::construct_from_test_body_closure_16);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructProcessCrashClosure<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>: construct(&self, __f: Ptr<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>) = Self::construct_from_test_body_closure_17);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as ConstructProcessCrashClosure<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance>: construct(&self, __f: Ptr<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance>) = Self::construct_from_test_body_closure_18);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*mut LocationReference, *const __policy_storage)> as ConstructGenerateArrayLengthClosure<Ptr<GenerateArrayLengthClosure>, GenerateArrayLengthClosure>: construct(&self, __f: Ptr<GenerateArrayLengthClosure>) = Self::construct_from_generate_array_length_closure);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<FuzzOneClosure>: construct(&self, __f: Ptr<FuzzOneClosure>) = Self::construct_from_fuzz_one_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<CallOnceClosure<StartupData>>: construct(&self, __f: Ptr<CallOnceClosure<StartupData>>) = Self::construct_from_call_once_closure_3);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<CallOnceClosureCodeRange>: construct(&self, __f: Ptr<CallOnceClosureCodeRange>) = Self::construct_from_call_once_closure_5);
#[cfg(feature = "shell")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<CallOnceClosure<FunctionCallbackInfo<Value>>>: construct(&self, __f: Ptr<CallOnceClosure<FunctionCallbackInfo<Value>>>) = Self::construct_from_call_once_closure_4);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<CallOnceClosure<rt::c_void>>: construct(&self, __f: Ptr<CallOnceClosure<rt::c_void>>) = Self::construct_from_call_once_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<once::CallOnceClosure>: construct(&self, __f: Ptr<once::CallOnceClosure>) = Self::construct_from_call_once_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<ExtractToFixedArrayClosure<Smi>>: construct(&self, __f: Ptr<ExtractToFixedArrayClosure<Smi>>) = Self::construct_from_extract_to_fixed_array_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<ExtractToFixedArrayClosure<IntPtrT>>: construct(&self, __f: Ptr<ExtractToFixedArrayClosure<IntPtrT>>) = Self::construct_from_extract_to_fixed_array_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>: construct(&self, __f: Ptr<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>) = Self::construct_from_test_body_closure_19);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>: construct(&self, __f: Ptr<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>) = Self::construct_from_test_body_closure_20);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<MicrotaskQueueTestBufferGrowthTestTestBodyClosure>: construct(&self, __f: Ptr<MicrotaskQueueTestBufferGrowthTestTestBodyClosure>) = Self::construct_from_test_body_closure_21);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>: construct(&self, __f: Ptr<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_22);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>: construct(&self, __f: Ptr<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>) = Self::construct_from_test_body_closure_23);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<MicrotaskQueueTestVisitRootTestTestBodyClosure>: construct(&self, __f: Ptr<MicrotaskQueueTestVisitRootTestTestBodyClosure>) = Self::construct_from_test_body_closure_24);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<MicrotaskQueueTestVisitRootTestTestBodyClosure_2>: construct(&self, __f: Ptr<MicrotaskQueueTestVisitRootTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_25);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>: construct(&self, __f: Ptr<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>) = Self::construct_from_test_body_closure_26);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructTestBodyClosure_3<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>: construct(&self, __f: Ptr<CrossThreadPersistentTestRetainStronglyOnDifferentThreadTestTestBodyClosure>) = Self::construct_from_test_body_closure_27);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructTestBodyClosure_3<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>: construct(&self, __f: Ptr<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>) = Self::construct_from_test_body_closure_28);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>: construct(&self, __f: Ptr<CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>) = Self::construct_from_test_body_closure_29);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<SetTimeAndWakeUpRunnerClosure>: construct(&self, __f: Ptr<SetTimeAndWakeUpRunnerClosure>) = Self::construct_from_set_time_and_wake_up_runner_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure>) = Self::construct_from_test_body_closure_30);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_31);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3>) = Self::construct_from_test_body_closure_32);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure>) = Self::construct_from_test_body_closure_33);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2>) = Self::construct_from_test_body_closure_34);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3>) = Self::construct_from_test_body_closure_35);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure>) = Self::construct_from_test_body_closure_36);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_37);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3>) = Self::construct_from_test_body_closure_38);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure>) = Self::construct_from_test_body_closure_39);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_40);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure>) = Self::construct_from_test_body_closure_41);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_42);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure>) = Self::construct_from_test_body_closure_43);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_44);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure>) = Self::construct_from_test_body_closure_45);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<PostingThreadRunClosure>: construct(&self, __f: Ptr<PostingThreadRunClosure>) = Self::construct_from_run_closure_5);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure>) = Self::construct_from_test_body_closure_46);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_47);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3>) = Self::construct_from_test_body_closure_48);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure>) = Self::construct_from_test_body_closure_49);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_50);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3>) = Self::construct_from_test_body_closure_51);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4>) = Self::construct_from_test_body_closure_52);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5>: construct(&self, __f: Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5>) = Self::construct_from_test_body_closure_53);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<BreakPointClosure>: construct(&self, __f: Ptr<BreakPointClosure>) = Self::construct_from_break_point_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<GTestTestAdaptorTestBodyClosure>: construct(&self, __f: Ptr<GTestTestAdaptorTestBodyClosure>) = Self::construct_from_test_body_closure_54);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<ConfigurationClosure>: construct(&self, __f: Ptr<ConfigurationClosure>) = Self::construct_from_configuration_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructTestBodyClosureStdFunctionAdaptor_3<StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>: construct(&self, __f: Ptr<StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>) = Self::construct_from_test_body_closure_std_function_adaptor_14);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage)> as ConstructTestBodyClosureStdFunctionAdaptor_3<ActionAdaptor<function_6>>: construct(&self, __f: Ptr<ActionAdaptor<function_6>>) = Self::construct_from_action_adaptor_8);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)> as ConstructGenerateArrayLengthClosure<Ptr<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>, ImplSetMoreFunctionsCanBeSerializedCallbackClosure>: construct(&self, __f: Ptr<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>) = Self::construct_from_set_more_functions_can_be_serialized_callback_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)> as ConstructGenerateArrayLengthClosure<Ptr<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>, WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>: construct(&self, __f: Ptr<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>) = Self::construct_from_set_more_functions_can_be_serialized_callback_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)> as Construct<RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure>: construct(&self, __f: Ptr<RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure>) = Self::construct_from_run_stream_test_more_functions_can_be_serialized_callback_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)> as Construct<RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure>: construct(&self, __f: Ptr<RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure>) = Self::construct_from_run_stream_test_more_functions_can_be_serialized_callback_with_timeout_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const FlatSubject)> as Construct<RegExpMatchGlobalClosure>: construct(&self, __f: Ptr<RegExpMatchGlobalClosure>) = Self::construct_from_regexp_match_global_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const FlatSubject)> as Construct<ReplaceMatchesClosure>: construct(&self, __f: Ptr<ReplaceMatchesClosure>) = Self::construct_from_replace_matches_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const FlatSubject)> as Construct<ConstructNewResultFromMatchInfoClosure>: construct(&self, __f: Ptr<ConstructNewResultFromMatchInfoClosure>) = Self::construct_from_construct_new_result_from_match_info_closure);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const RegexParser)> as Construct<Closure_2>: construct(&self, __f: Ptr<Closure_2>) = Self::construct_from_closure_2);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const RegexParser)> as Construct<test_disasm_regex_helper::Closure>: construct(&self, __f: Ptr<test_disasm_regex_helper::Closure>) = Self::construct_from_closure_3);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Node)> as Construct<SpeculativeNumberEqualClosure>: construct(&self, __f: Ptr<SpeculativeNumberEqualClosure>) = Self::construct_from_speculative_number_equal_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Node)> as Construct<JSEqualClosure>: construct(&self, __f: Ptr<JSEqualClosure>) = Self::construct_from_js_equal_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Node)> as Construct<TestSloppyEqualityFactoryOperatorChangeClosure>: construct(&self, __f: Ptr<TestSloppyEqualityFactoryOperatorChangeClosure>) = Self::construct_from_operator_change_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Graph)> as ConstructGenerateArrayLengthClosure<Ptr<TSSimd256VerifyScopeClosure>, TSSimd256VerifyScopeClosure>: construct(&self, __f: Ptr<TSSimd256VerifyScopeClosure>) = Self::construct_from_ts_simd256_verify_scope_closure);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ostream)> as Construct<VisitClosure>: construct(&self, __f: Ptr<VisitClosure>) = Self::construct_from_visit_closure);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ostream)> as Construct<WriteFieldOffsetGetterClosure>: construct(&self, __f: Ptr<WriteFieldOffsetGetterClosure>) = Self::construct_from_write_field_offset_getter_closure);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ostream)> as Construct<ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2>: construct(&self, __f: Ptr<ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2>) = Self::construct_from_generate_exported_macros_assembler_closure);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)> as ConstructGenerateMacroFunctionDeclarationClosure<GenerateMacroFunctionDeclarationClosure>: construct(&self, __f: Ptr<GenerateMacroFunctionDeclarationClosure>) = Self::construct_from_generate_macro_function_declaration_closure);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)> as ConstructGenerateMacroFunctionDeclarationClosure<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>: construct(&self, __f: Ptr<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>) = Self::construct_from_generate_exported_macros_assembler_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut shared_ptr<NativeModule>)> as Construct<TestModuleSharingBetweenIsolatesClosure>: construct(&self, __f: Ptr<TestModuleSharingBetweenIsolatesClosure>) = Self::construct_from_test_module_sharing_between_isolates_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize)> as Construct<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure>: construct(&self, __f: Ptr<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure>) = Self::construct_from_test_body_closure_55);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize)> as Construct<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2>: construct(&self, __f: Ptr<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_56);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut CompiledWasmModule)> as Construct<WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure>: construct(&self, __f: Ptr<WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure>) = Self::construct_from_wasm_streaming_more_functions_can_be_serialized_callback_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate, GCType, GCCallbackFlags)> as ConstructTestBodyClosure<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>: construct(&self, __f: Ptr<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure>) = Self::construct_from_test_body_closure_57);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate, GCType, GCCallbackFlags)> as ConstructTestBodyClosure<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>: construct(&self, __f: Ptr<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_58);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ArrayBuiltinsAssembler)> as Construct<rt::MemberFn>: construct(&self, __f: Ptr<rt::MemberFn>) = Self::construct_from_member_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle_2<Code>)> as ConstructGetKeywordValuesFromLocaleClosure<SetupBuiltinsInternalClosure>: construct(&self, __f: Ptr<SetupBuiltinsInternalClosure>) = Self::construct_from_setup_builtins_internal_closure);
#[cfg(feature = "tests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle_2<Code>)> as ConstructGetKeywordValuesFromLocaleClosure<CodeAssemblerTesterClosure_4>: construct(&self, __f: Ptr<CodeAssemblerTesterClosure_4>) = Self::construct_from_code_assembler_tester_closure_4);
#[cfg(feature = "tests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle_2<Code>)> as ConstructGetKeywordValuesFromLocaleClosure<CodeAssemblerTesterClosure_5>: construct(&self, __f: Ptr<CodeAssemblerTesterClosure_5>) = Self::construct_from_code_assembler_tester_closure_5);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle_2<Code>)> as ConstructGetKeywordValuesFromLocaleClosure<CodeAssemblerTesterClosure_6>: construct(&self, __f: Ptr<CodeAssemblerTesterClosure_6>) = Self::construct_from_code_assembler_tester_closure_6);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Handle_2<DebugInfo>)> as Construct<RemoveAllCoverageInfosClosure>: construct(&self, __f: Ptr<RemoveAllCoverageInfosClosure>) = Self::construct_from_remove_all_coverage_infos_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Handle_2<DebugInfo>)> as Construct<ClearAllDebuggerHintsClosure>: construct(&self, __f: Ptr<ClearAllDebuggerHintsClosure>) = Self::construct_from_clear_all_debugger_hints_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Handle_2<NativeContext>)> as Construct<CollectTemporaryNativeContextTagsClosure>: construct(&self, __f: Ptr<CollectTemporaryNativeContextTagsClosure>) = Self::construct_from_collect_temporary_native_context_tags_closure);
#[cfg(feature = "testing")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)> as ConstructGenerateArrayLengthClosure<Ptr<CreateContextClosure>, CreateContextClosure>: construct(&self, __f: Ptr<CreateContextClosure>) = Self::construct_from_create_context_closure);
#[cfg(feature = "testing")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)> as ConstructGenerateArrayLengthClosure<Ptr<ConnectSessionClosure>, ConnectSessionClosure>: construct(&self, __f: Ptr<ConnectSessionClosure>) = Self::construct_from_connect_session_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)> as ConstructGetKeywordValuesFromLocaleClosure<TryEmitInlineSmiCompareClosure_2<{ Operation::StrictEqual as u8 }, { builtin::StrictEqual_SignedSmall_Baseline }, { builtin::StrictEqual_Generic_Baseline }>>: construct(&self, __f: Ptr<TryEmitInlineSmiCompareClosure_2<{ Operation::StrictEqual as u8 }, { builtin::StrictEqual_SignedSmall_Baseline }, { builtin::StrictEqual_Generic_Baseline }>>) = Self::construct_from_try_emit_inline_smi_compare_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)> as ConstructGetKeywordValuesFromLocaleClosure<TryEmitInlineSmiCompareClosure<{ Operation::GreaterThan as u8 }, { builtin::GreaterThan_SignedSmall_Baseline }, { builtin::GreaterThan_Generic_Baseline }>>: construct(&self, __f: Ptr<TryEmitInlineSmiCompareClosure<{ Operation::GreaterThan as u8 }, { builtin::GreaterThan_SignedSmall_Baseline }, { builtin::GreaterThan_Generic_Baseline }>>) = Self::construct_from_try_emit_inline_smi_compare_closure_5);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)> as ConstructGetKeywordValuesFromLocaleClosure<TryEmitInlineSmiCompareClosure<{ Operation::LessThanOrEqual as u8 }, { builtin::LessThanOrEqual_SignedSmall_Baseline }, { builtin::LessThanOrEqual_Generic_Baseline }>>: construct(&self, __f: Ptr<TryEmitInlineSmiCompareClosure<{ Operation::LessThanOrEqual as u8 }, { builtin::LessThanOrEqual_SignedSmall_Baseline }, { builtin::LessThanOrEqual_Generic_Baseline }>>) = Self::construct_from_try_emit_inline_smi_compare_closure_4);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)> as ConstructGetKeywordValuesFromLocaleClosure<TryEmitInlineSmiCompareClosure<{ Operation::GreaterThanOrEqual as u8 }, { builtin::GreaterThanOrEqual_SignedSmall_Baseline }, { builtin::GreaterThanOrEqual_Generic_Baseline }>>: construct(&self, __f: Ptr<TryEmitInlineSmiCompareClosure<{ Operation::GreaterThanOrEqual as u8 }, { builtin::GreaterThanOrEqual_SignedSmall_Baseline }, { builtin::GreaterThanOrEqual_Generic_Baseline }>>) = Self::construct_from_try_emit_inline_smi_compare_closure_6);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)> as ConstructGetKeywordValuesFromLocaleClosure<TryEmitInlineSmiCompareClosure<{ Operation::LessThan as u8 }, { builtin::LessThan_SignedSmall_Baseline }, { builtin::LessThan_Generic_Baseline }>>: construct(&self, __f: Ptr<TryEmitInlineSmiCompareClosure<{ Operation::LessThan as u8 }, { builtin::LessThan_SignedSmall_Baseline }, { builtin::LessThan_Generic_Baseline }>>) = Self::construct_from_try_emit_inline_smi_compare_closure_3);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)> as ConstructGetKeywordValuesFromLocaleClosure<TryEmitInlineSmiCompareClosure_2<{ Operation::Equal as u8 }, { builtin::Equal_SignedSmall_Baseline }, { builtin::Equal_Generic_Baseline }>>: construct(&self, __f: Ptr<TryEmitInlineSmiCompareClosure_2<{ Operation::Equal as u8 }, { builtin::Equal_SignedSmall_Baseline }, { builtin::Equal_Generic_Baseline }>>) = Self::construct_from_try_emit_inline_smi_compare_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u8, *mut TNode<IntPtrT>)> as ConstructGetKeywordValuesFromLocaleClosure<CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>>: construct(&self, __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>>) = Self::construct_from_fill_fixed_array_with_value_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u8, *mut TNode<IntPtrT>)> as ConstructGetKeywordValuesFromLocaleClosure<CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>>: construct(&self, __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>>) = Self::construct_from_fill_fixed_array_with_value_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Code>)> as Construct<HandleStoreICProtoHandlerClosure>: construct(&self, __f: Ptr<HandleStoreICProtoHandlerClosure>) = Self::construct_from_handle_store_ic_proto_handler_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_107 as ConstructTestBodyClosure<GenerateWeakCollectionSetImplClosure>: construct(&self, __f: Ptr<GenerateWeakCollectionSetImplClosure>) = Self::construct_from_generate_weak_collection_set_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_107 as ConstructTestBodyClosure<GenerateWeakMapPrototypeGetOrInsertImplClosure>: construct(&self, __f: Ptr<GenerateWeakMapPrototypeGetOrInsertImplClosure>) = Self::construct_from_generate_weak_map_prototype_get_or_insert_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_108 as ConstructGetKeywordValuesFromLocaleClosure<CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>>: construct(&self, __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>>) = Self::construct_from_fill_fixed_array_with_value_closure_3);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_108 as ConstructGetKeywordValuesFromLocaleClosure<CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>>: construct(&self, __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>>) = Self::construct_from_fill_fixed_array_with_value_closure_4);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_108 as ConstructGetKeywordValuesFromLocaleClosure<CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>>: construct(&self, __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>>) = Self::construct_from_fill_fixed_array_with_value_closure_5);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_108 as ConstructGetKeywordValuesFromLocaleClosure<CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>>: construct(&self, __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>>) = Self::construct_from_fill_fixed_array_with_value_closure_6);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_108 as ConstructGetKeywordValuesFromLocaleClosure<CodeStubAssemblerFillFixedArrayWithValueClosure_4<IntPtrT>>: construct(&self, __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_4<IntPtrT>>) = Self::construct_from_fill_fixed_array_with_value_closure_7);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_108 as ConstructGetKeywordValuesFromLocaleClosure<CodeStubAssemblerFillFixedArrayWithValueClosure_4<Smi>>: construct(&self, __f: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_4<Smi>>) = Self::construct_from_fill_fixed_array_with_value_closure_8);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_108 as ConstructGetKeywordValuesFromLocaleClosure<MoveElementsClosure>: construct(&self, __f: Ptr<MoveElementsClosure>) = Self::construct_from_move_elements_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<CloneElementsOfFixedArrayClosure>: construct(&self, __f: Ptr<CloneElementsOfFixedArrayClosure>) = Self::construct_from_clone_elements_of_fixed_array_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>: construct(&self, __f: Ptr<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>) = Self::construct_from_generate_create_object_from_slow_boilerplate_helper_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>: construct(&self, __f: Ptr<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>) = Self::construct_from_add_constructor_entries_from_fast_js_array_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>: construct(&self, __f: Ptr<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>) = Self::construct_from_add_constructor_entries_from_fast_js_array_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<AddConstructorEntriesFromSetClosure>: construct(&self, __f: Ptr<AddConstructorEntriesFromSetClosure>) = Self::construct_from_add_constructor_entries_from_set_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<CopyStringCharactersClosure<RawPtrT>>: construct(&self, __f: Ptr<CopyStringCharactersClosure<RawPtrT>>) = Self::construct_from_copy_string_characters_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<CopyStringCharactersClosure<String>>: construct(&self, __f: Ptr<CopyStringCharactersClosure<String>>) = Self::construct_from_copy_string_characters_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<AllocAndCopyStringCharactersClosure<RawPtrT>>: construct(&self, __f: Ptr<AllocAndCopyStringCharactersClosure<RawPtrT>>) = Self::construct_from_alloc_and_copy_string_characters_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<AllocAndCopyStringCharactersClosure<String>>: construct(&self, __f: Ptr<AllocAndCopyStringCharactersClosure<String>>) = Self::construct_from_alloc_and_copy_string_characters_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<FastCloneJSObjectClosure>: construct(&self, __f: Ptr<FastCloneJSObjectClosure>) = Self::construct_from_fast_clone_js_object_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<LookupLinearClosure<TransitionArray>>: construct(&self, __f: Ptr<LookupLinearClosure<TransitionArray>>) = Self::construct_from_lookup_linear_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<LookupLinearClosure<DescriptorArray>>: construct(&self, __f: Ptr<LookupLinearClosure<DescriptorArray>>) = Self::construct_from_lookup_linear_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<BuildFastArrayForEachClosure<Smi>>: construct(&self, __f: Ptr<BuildFastArrayForEachClosure<Smi>>) = Self::construct_from_build_fast_array_for_each_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<BuildFastArrayForEachClosure<IntPtrT>>: construct(&self, __f: Ptr<BuildFastArrayForEachClosure<IntPtrT>>) = Self::construct_from_build_fast_array_for_each_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<CopyRangeClosureSmi>: construct(&self, __f: Ptr<CopyRangeClosureSmi>) = Self::construct_from_copy_range_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<CopyRangeClosureObject>: construct(&self, __f: Ptr<CopyRangeClosureObject>) = Self::construct_from_copy_range_closure_2);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Construct<CallFunctionWithStackPointerChecksClosure>: construct(&self, __f: Ptr<CallFunctionWithStackPointerChecksClosure>) = Self::construct_from_call_function_with_stack_pointer_checks_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_109 as ConstructGetKeywordValuesFromLocaleClosure<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>: construct(&self, __f: Ptr<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>) = Self::construct_from_set_or_copy_data_properties_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_109 as ConstructGetKeywordValuesFromLocaleClosure<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>: construct(&self, __f: Ptr<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>) = Self::construct_from_set_or_copy_data_properties_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_109 as ConstructGetKeywordValuesFromLocaleClosure<GenerateCloneObjectICSlowClosure>: construct(&self, __f: Ptr<GenerateCloneObjectICSlowClosure>) = Self::construct_from_generate_clone_object_ic_slow_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_111 as ConstructGenerateAsyncFromSyncIteratorPrototypeReturnImplClosure<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>: construct(&self, __f: Ptr<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>) = Self::construct_from_generate_async_from_sync_iterator_prototype_return_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_111 as ConstructGenerateAsyncFromSyncIteratorPrototypeReturnImplClosure<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>: construct(&self, __f: Ptr<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>) = Self::construct_from_generate_async_from_sync_iterator_prototype_throw_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)> as Construct<GenerateStringPrototypeReplaceImplClosure>: construct(&self, __f: Ptr<GenerateStringPrototypeReplaceImplClosure>) = Self::construct_from_generate_string_prototype_replace_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)> as Construct<GenerateStringPrototypeMatchAllImplClosure>: construct(&self, __f: Ptr<GenerateStringPrototypeMatchAllImplClosure>) = Self::construct_from_generate_string_prototype_match_all_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)> as Construct<GenerateStringPrototypeSplitImplClosure>: construct(&self, __f: Ptr<GenerateStringPrototypeSplitImplClosure>) = Self::construct_from_generate_string_prototype_split_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)> as Construct<ExitPointClosure>: construct(&self, __f: Ptr<ExitPointClosure>) = Self::construct_from_exit_point_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>, *mut CodeAssemblerLabel)> as ConstructGetKeywordValuesFromLocaleClosure<FindKeyIndexForInsertionClosure>: construct(&self, __f: Ptr<FindKeyIndexForInsertionClosure>) = Self::construct_from_find_key_index_for_insertion_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>, *mut CodeAssemblerLabel)> as ConstructGetKeywordValuesFromLocaleClosure<FindKeyIndexForKeyClosure>: construct(&self, __f: Ptr<FindKeyIndexForKeyClosure>) = Self::construct_from_find_key_index_for_key_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_112 as ConstructTestBodyClosure<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet>>: construct(&self, __f: Ptr<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashSet>>) = Self::construct_from_find_ordered_hash_table_entry_for_smi_key_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_112 as ConstructTestBodyClosure<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap>>: construct(&self, __f: Ptr<FindOrderedHashTableEntryForSmiKeyClosure<OrderedHashMap>>) = Self::construct_from_find_ordered_hash_table_entry_for_smi_key_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_112 as ConstructTestBodyClosure<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet>>: construct(&self, __f: Ptr<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashSet>>) = Self::construct_from_find_ordered_hash_table_entry_for_string_key_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_112 as ConstructTestBodyClosure<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap>>: construct(&self, __f: Ptr<FindOrderedHashTableEntryForStringKeyClosure<OrderedHashMap>>) = Self::construct_from_find_ordered_hash_table_entry_for_string_key_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_112 as ConstructTestBodyClosure<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap>>: construct(&self, __f: Ptr<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashMap>>) = Self::construct_from_find_ordered_hash_table_entry_for_heap_number_key_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_112 as ConstructTestBodyClosure<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet>>: construct(&self, __f: Ptr<FindOrderedHashTableEntryForHeapNumberKeyClosure<OrderedHashSet>>) = Self::construct_from_find_ordered_hash_table_entry_for_heap_number_key_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_112 as ConstructTestBodyClosure<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet>>: construct(&self, __f: Ptr<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashSet>>) = Self::construct_from_find_ordered_hash_table_entry_for_bigint_key_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_112 as ConstructTestBodyClosure<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap>>: construct(&self, __f: Ptr<FindOrderedHashTableEntryForBigIntKeyClosure<OrderedHashMap>>) = Self::construct_from_find_ordered_hash_table_entry_for_bigint_key_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_112 as ConstructTestBodyClosure<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet>>: construct(&self, __f: Ptr<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashSet>>) = Self::construct_from_find_ordered_hash_table_entry_for_other_key_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_112 as ConstructTestBodyClosure<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap>>: construct(&self, __f: Ptr<FindOrderedHashTableEntryForOtherKeyClosure<OrderedHashMap>>) = Self::construct_from_find_ordered_hash_table_entry_for_other_key_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_113 as ConstructGetKeywordValuesFromLocaleClosure<TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>>: construct(&self, __f: Ptr<TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>>) = Self::construct_from_transition_and_update_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_114 as ConstructGetKeywordValuesFromLocaleClosure<TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>>: construct(&self, __f: Ptr<TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>>) = Self::construct_from_transition_and_update_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Smi>)> as Construct<GenerateBinaryOpAndTryPatchCodeClosure>: construct(&self, __f: Ptr<GenerateBinaryOpAndTryPatchCodeClosure>) = Self::construct_from_generate_binary_op_and_try_patch_code_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Smi>)> as Construct<GenerateUnaryOpAndTryPatchCodeClosure>: construct(&self, __f: Ptr<GenerateUnaryOpAndTryPatchCodeClosure>) = Self::construct_from_generate_unary_op_and_try_patch_code_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Smi>)> as ConstructGenerateArrayLengthClosure<Ptr<MakeVectorSlotFeedbackUpdaterClosure>, MakeVectorSlotFeedbackUpdaterClosure>: construct(&self, __f: Ptr<MakeVectorSlotFeedbackUpdaterClosure>) = Self::construct_from_make_vector_slot_feedback_updater_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_115 as ConstructGenerateGetPropertyImplClosure<GetPropertyAssemblerGenerateGetPropertyImplClosure_2>: construct(&self, __f: Ptr<GetPropertyAssemblerGenerateGetPropertyImplClosure_2>) = Self::construct_from_generate_get_property_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_115 as ConstructGenerateGetPropertyImplClosure<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2>: construct(&self, __f: Ptr<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2>) = Self::construct_from_generate_get_property_with_receiver_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_115 as ConstructGenerateGetPropertyImplClosure<CodeStubAssemblerHasPropertyClosure>: construct(&self, __f: Ptr<CodeStubAssemblerHasPropertyClosure>) = Self::construct_from_has_property_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_116 as ConstructGenerateGetPropertyImplClosure<GetPropertyAssemblerGenerateGetPropertyImplClosure>: construct(&self, __f: Ptr<GetPropertyAssemblerGenerateGetPropertyImplClosure>) = Self::construct_from_generate_get_property_impl_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_116 as ConstructGenerateGetPropertyImplClosure<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure>: construct(&self, __f: Ptr<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure>) = Self::construct_from_generate_get_property_with_receiver_impl_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_116 as ConstructGenerateGetPropertyImplClosure<CodeStubAssemblerHasPropertyClosure_2>: construct(&self, __f: Ptr<CodeStubAssemblerHasPropertyClosure_2>) = Self::construct_from_has_property_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<JSAny>)> as Construct<GenerateArrayPrototypePushImplClosure>: construct(&self, __f: Ptr<GenerateArrayPrototypePushImplClosure>) = Self::construct_from_generate_array_prototype_push_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<JSAny>)> as Construct<GenerateWasmStringToLowerCaseIntlImplClosure>: construct(&self, __f: Ptr<GenerateWasmStringToLowerCaseIntlImplClosure>) = Self::construct_from_generate_wasm_string_to_lower_case_intl_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<JSAny>)> as Construct<GenerateStringToLowerCaseIntlImplClosure>: construct(&self, __f: Ptr<GenerateStringToLowerCaseIntlImplClosure>) = Self::construct_from_generate_string_to_lower_case_intl_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<JSAny>)> as Construct<GenerateObjectAssignImplClosure>: construct(&self, __f: Ptr<GenerateObjectAssignImplClosure>) = Self::construct_from_generate_object_assign_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<JSAny>)> as Construct<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>: construct(&self, __f: Ptr<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>) = Self::construct_from_generate_string_from_char_code_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<JSAny>)> as Construct<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>: construct(&self, __f: Ptr<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>) = Self::construct_from_generate_string_from_char_code_impl_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<JSAny>)> as Construct<BuildAppendJSArrayClosure>: construct(&self, __f: Ptr<BuildAppendJSArrayClosure>) = Self::construct_from_build_append_js_array_closure);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<JSAny>)> as Construct<TestArgumentsForEachClosure>: construct(&self, __f: Ptr<TestArgumentsForEachClosure>) = Self::construct_from_test_arguments_for_each_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject)> as ConstructTestBodyClosure<RunInternalClosure>: construct(&self, __f: Ptr<RunInternalClosure>) = Self::construct_from_run_internal_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject)> as ConstructTestBodyClosure<ClearFlushedJsFunctionsClosure>: construct(&self, __f: Ptr<ClearFlushedJsFunctionsClosure>) = Self::construct_from_clear_flushed_js_functions_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject)> as ConstructTestBodyClosure<ProcessJSWeakRefsClosure>: construct(&self, __f: Ptr<ProcessJSWeakRefsClosure>) = Self::construct_from_process_js_weak_refs_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject)> as ConstructTestBodyClosure<ProcessWeakCellsClosure>: construct(&self, __f: Ptr<ProcessWeakCellsClosure>) = Self::construct_from_process_weak_cells_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject)> as ConstructTestBodyClosure<SharedFunctionInfoClosure>: construct(&self, __f: Ptr<SharedFunctionInfoClosure>) = Self::construct_from_shared_function_info_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)> as Construct<MapUpdaterCompleteInobjectSlackTrackingClosure>: construct(&self, __f: Ptr<MapUpdaterCompleteInobjectSlackTrackingClosure>) = Self::construct_from_complete_inobject_slack_tracking_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)> as Construct<MapUpdaterCompleteInobjectSlackTrackingClosure_2>: construct(&self, __f: Ptr<MapUpdaterCompleteInobjectSlackTrackingClosure_2>) = Self::construct_from_complete_inobject_slack_tracking_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_118 as ConstructTestBodyClosure<GetPrivateMembersClosure>: construct(&self, __f: Ptr<GetPrivateMembersClosure>) = Self::construct_from_get_private_members_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_118 as ConstructTestBodyClosure<GetPrivateMembersClosure_2>: construct(&self, __f: Ptr<GetPrivateMembersClosure_2>) = Self::construct_from_get_private_members_closure_2);
#[cfg(feature = "tests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> as Construct<CodeAssemblerTesterClosure_7>: construct(&self, __f: Ptr<CodeAssemblerTesterClosure_7>) = Self::construct_from_code_assembler_tester_closure_7);
#[cfg(feature = "tests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> as Construct<CodeAssemblerTesterClosure_8>: construct(&self, __f: Ptr<CodeAssemblerTesterClosure_8>) = Self::construct_from_code_assembler_tester_closure_8);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> as Construct<CodeAssemblerTesterClosure_9>: construct(&self, __f: Ptr<CodeAssemblerTesterClosure_9>) = Self::construct_from_code_assembler_tester_closure_9);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> as ConstructGenerateArrayLengthClosure<Option<unsafe fn(*mut CodeAssemblerState)>, Option<unsafe fn(*mut CodeAssemblerState)>>: construct(&self, __f: Option<unsafe fn(*mut CodeAssemblerState)>) = Self::construct_from_fn_11);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node)> as Construct<JSCallReducerAssemblerClosure>: construct(&self, __f: Ptr<JSCallReducerAssemblerClosure>) = Self::construct_from_js_call_reducer_assembler_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node)> as Construct<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure>: construct(&self, __f: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure>) = Self::construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node)> as Construct<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2>: construct(&self, __f: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2>) = Self::construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_2);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node)> as Construct<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3>: construct(&self, __f: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3>) = Self::construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_3);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node)> as Construct<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4>: construct(&self, __f: Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4>) = Self::construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_4);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction)> as ConstructGetKeywordValuesFromLocaleClosure<EscapeAnalysisClosure>: construct(&self, __f: Ptr<EscapeAnalysisClosure>) = Self::construct_from_escape_analysis_closure);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)> as ConstructGetKeywordValuesFromLocaleClosure<TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>>: construct(&self, __f: Ptr<TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>>) = Self::construct_from_refine_types_after_branch_closure_4);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)> as ConstructGetKeywordValuesFromLocaleClosure<TypeInferenceReducerRefineTypesAfterBranchClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>: construct(&self, __f: Ptr<TypeInferenceReducerRefineTypesAfterBranchClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>) = Self::construct_from_refine_types_after_branch_closure_3);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestAllocationClosure<CSATestRunner>>: construct(&self, __f: Ptr<TestAllocationClosure<CSATestRunner>>) = Self::construct_from_test_allocation_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestSimpleAddClosure<CSATestRunner>>: construct(&self, __f: Ptr<TestSimpleAddClosure<CSATestRunner>>) = Self::construct_from_test_simple_add_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestSimpleUpdateClosure<CSATestRunner>>: construct(&self, __f: Ptr<TestSimpleUpdateClosure<CSATestRunner>>) = Self::construct_from_test_simple_update_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestSimpleDeleteClosure<CSATestRunner>>: construct(&self, __f: Ptr<TestSimpleDeleteClosure<CSATestRunner>>) = Self::construct_from_test_simple_delete_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestAddAtBoundariesClosure<CSATestRunner>>: construct(&self, __f: Ptr<TestAddAtBoundariesClosure<CSATestRunner>>) = Self::construct_from_test_add_at_boundaries_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestUpdateAtBoundariesClosure<CSATestRunner>>: construct(&self, __f: Ptr<TestUpdateAtBoundariesClosure<CSATestRunner>>) = Self::construct_from_test_update_at_boundaries_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestDeleteAtBoundariesClosure<CSATestRunner>>: construct(&self, __f: Ptr<TestDeleteAtBoundariesClosure<CSATestRunner>>) = Self::construct_from_test_delete_at_boundaries_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestOverwritePresentAtBoundariesClosure<CSATestRunner>>: construct(&self, __f: Ptr<TestOverwritePresentAtBoundariesClosure<CSATestRunner>>) = Self::construct_from_test_overwrite_present_at_boundaries_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<SharedSwissTableTestsTestEmptyClosure<CSATestRunner>>: construct(&self, __f: Ptr<SharedSwissTableTestsTestEmptyClosure<CSATestRunner>>) = Self::construct_from_test_empty_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>>: construct(&self, __f: Ptr<SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>>) = Self::construct_from_test_empty_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>>: construct(&self, __f: Ptr<SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>>) = Self::construct_from_test_empty_closure_3);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>>: construct(&self, __f: Ptr<SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>>) = Self::construct_from_test_empty_closure_4);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>>: construct(&self, __f: Ptr<SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>>) = Self::construct_from_test_empty_closure_5);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestResize1Closure<CSATestRunner>>: construct(&self, __f: Ptr<TestResize1Closure<CSATestRunner>>) = Self::construct_from_test_resize1_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestResize2Closure<CSATestRunner>>: construct(&self, __f: Ptr<TestResize2Closure<CSATestRunner>>) = Self::construct_from_test_resize2_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestAtFullCapacityClosure<CSATestRunner>>: construct(&self, __f: Ptr<TestAtFullCapacityClosure<CSATestRunner>>) = Self::construct_from_test_at_full_capacity_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestSameH2Closure<CSATestRunner>>: construct(&self, __f: Ptr<TestSameH2Closure<CSATestRunner>>) = Self::construct_from_test_same_h2_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestReAddSameKeyClosure<CSATestRunner>>: construct(&self, __f: Ptr<TestReAddSameKeyClosure<CSATestRunner>>) = Self::construct_from_test_re_add_same_key_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestBeyondInitialGroupClosure<CSATestRunner>>: construct(&self, __f: Ptr<TestBeyondInitialGroupClosure<CSATestRunner>>) = Self::construct_from_test_beyond_initial_group_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestRehashInplaceClosure<CSATestRunner>>: construct(&self, __f: Ptr<TestRehashInplaceClosure<CSATestRunner>>) = Self::construct_from_test_rehash_inplace_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestShrinkClosure<CSATestRunner>>: construct(&self, __f: Ptr<TestShrinkClosure<CSATestRunner>>) = Self::construct_from_test_shrink_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestShrinkToInitialClosure<CSATestRunner>>: construct(&self, __f: Ptr<TestShrinkToInitialClosure<CSATestRunner>>) = Self::construct_from_test_shrink_to_initial_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Construct<TestShrinkOnDeleteClosure<CSATestRunner>>: construct(&self, __f: Ptr<TestShrinkOnDeleteClosure<CSATestRunner>>) = Self::construct_from_test_shrink_on_delete_closure);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestAllocationClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestAllocationClosure<RuntimeTestRunner>>) = Self::construct_from_test_allocation_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestSimpleAddClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestSimpleAddClosure<RuntimeTestRunner>>) = Self::construct_from_test_simple_add_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestSimpleUpdateClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestSimpleUpdateClosure<RuntimeTestRunner>>) = Self::construct_from_test_simple_update_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestSimpleDeleteClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestSimpleDeleteClosure<RuntimeTestRunner>>) = Self::construct_from_test_simple_delete_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestAddAtBoundariesClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestAddAtBoundariesClosure<RuntimeTestRunner>>) = Self::construct_from_test_add_at_boundaries_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestUpdateAtBoundariesClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestUpdateAtBoundariesClosure<RuntimeTestRunner>>) = Self::construct_from_test_update_at_boundaries_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestDeleteAtBoundariesClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestDeleteAtBoundariesClosure<RuntimeTestRunner>>) = Self::construct_from_test_delete_at_boundaries_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>>) = Self::construct_from_test_overwrite_present_at_boundaries_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>>) = Self::construct_from_test_empty_closure_6);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>>: construct(&self, __f: Ptr<SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>>) = Self::construct_from_test_empty_closure_7);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>>: construct(&self, __f: Ptr<SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>>) = Self::construct_from_test_empty_closure_8);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>>: construct(&self, __f: Ptr<SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>>) = Self::construct_from_test_empty_closure_9);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>>: construct(&self, __f: Ptr<SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>>) = Self::construct_from_test_empty_closure_10);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestResize1Closure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestResize1Closure<RuntimeTestRunner>>) = Self::construct_from_test_resize1_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestResize2Closure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestResize2Closure<RuntimeTestRunner>>) = Self::construct_from_test_resize2_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestAtFullCapacityClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestAtFullCapacityClosure<RuntimeTestRunner>>) = Self::construct_from_test_at_full_capacity_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestSameH2Closure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestSameH2Closure<RuntimeTestRunner>>) = Self::construct_from_test_same_h2_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestReAddSameKeyClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestReAddSameKeyClosure<RuntimeTestRunner>>) = Self::construct_from_test_re_add_same_key_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestBeyondInitialGroupClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestBeyondInitialGroupClosure<RuntimeTestRunner>>) = Self::construct_from_test_beyond_initial_group_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestRehashInplaceClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestRehashInplaceClosure<RuntimeTestRunner>>) = Self::construct_from_test_rehash_inplace_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestShrinkClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestShrinkClosure<RuntimeTestRunner>>) = Self::construct_from_test_shrink_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestShrinkToInitialClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestShrinkToInitialClosure<RuntimeTestRunner>>) = Self::construct_from_test_shrink_to_initial_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Construct<TestShrinkOnDeleteClosure<RuntimeTestRunner>>: construct(&self, __f: Ptr<TestShrinkOnDeleteClosure<RuntimeTestRunner>>) = Self::construct_from_test_shrink_on_delete_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> as Construct<LanguageServerMessageGotoDefinitionTestTestBodyClosure>: construct(&self, __f: Ptr<LanguageServerMessageGotoDefinitionTestTestBodyClosure>) = Self::construct_from_test_body_closure_59);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> as Construct<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2>: construct(&self, __f: Ptr<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_60);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> as Construct<LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure>: construct(&self, __f: Ptr<LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure>) = Self::construct_from_test_body_closure_61);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> as Construct<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure>: construct(&self, __f: Ptr<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure>) = Self::construct_from_test_body_closure_62);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> as Construct<LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure>: construct(&self, __f: Ptr<LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure>) = Self::construct_from_test_body_closure_63);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> as Construct<LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure>: construct(&self, __f: Ptr<LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure>) = Self::construct_from_test_body_closure_64);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> as Construct<LanguageServerMessageInitializeRequestTestTestBodyClosure>: construct(&self, __f: Ptr<LanguageServerMessageInitializeRequestTestTestBodyClosure>) = Self::construct_from_test_body_closure_65);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> as Construct<LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure>: construct(&self, __f: Ptr<LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure>) = Self::construct_from_test_body_closure_66);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> as Construct<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure>: construct(&self, __f: Ptr<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure>) = Self::construct_from_test_body_closure_67);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> as ConstructGenerateArrayLengthClosure<Option<unsafe fn(*mut JsonValue)>, Option<unsafe fn(*mut JsonValue)>>: construct(&self, __f: Option<unsafe fn(*mut JsonValue)>) = Self::construct_from_fn_12);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)> as ConstructTestBodyClosure_2<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>: construct(&self, __f: Ptr<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>) = Self::construct_from_test_body_closure_68);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)> as ConstructTestBodyClosure_2<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>: construct(&self, __f: Ptr<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_69);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)> as ConstructTestBodyClosure_2<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>: construct(&self, __f: Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>) = Self::construct_from_test_body_closure_70);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)> as ConstructTestBodyClosure_2<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>: construct(&self, __f: Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>) = Self::construct_from_test_body_closure_71);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize) -> *mut rt::c_void> as ConstructPickRelatedClosure<TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure>: construct(&self, __f: Ptr<TestWithHeapInternalsAllocateExternalBackingStoreTestTestBodyClosure>) = Self::construct_from_test_body_closure_72);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> bool> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> bool>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_2 as NewCopy_3: new_copy(__f: Ptr<__policy_func_2>) -> Self = Self::new_copy_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Flags<i32, i32, i32>) -> bool> as NewCopy_3: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *const Flags<i32, i32, i32>) -> bool>>) -> Self = Self::new_copy_3);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Graph) -> bool> as NewCopy_3: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *const Graph) -> bool>>) -> Self = Self::new_copy_4);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> bool> as NewCopy_3: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> bool>>) -> Self = Self::new_copy_6);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_5 as NewCopy_3: new_copy(__f: Ptr<__policy_func_5>) -> Self = Self::new_copy_7);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, InstanceType) -> bool> as NewCopy_3: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, InstanceType) -> bool>>) -> Self = Self::new_copy_8);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> *const i8> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> *const i8>>) -> Self = Self::new_copy_9);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> f64> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> f64>>) -> Self = Self::new_copy_10);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64> as NewCopy_4: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64>>) -> Self = Self::new_copy_11);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f32) -> f64> as NewCopy_3: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, f32) -> f64>>) -> Self = Self::new_copy_12);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, isize) -> f64> as NewCopy_3: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, isize) -> f64>>) -> Self = Self::new_copy_14);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> f32> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> f32>>) -> Self = Self::new_copy_15);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> i32> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> i32>>) -> Self = Self::new_copy_16);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, i32) -> i32> as NewCopy_3: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, i32) -> i32>>) -> Self = Self::new_copy_17);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> isize> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> isize>>) -> Self = Self::new_copy_18);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64) -> isize> as NewCopy_3: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, f64) -> isize>>) -> Self = Self::new_copy_19);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> optional_2<EmbedderStackState>> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> optional_2<EmbedderStackState>>>) -> Self = Self::new_copy_20);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> optional_2<i32>> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> optional_2<i32>>>) -> Self = Self::new_copy_21);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_12 as NewCopy: new_copy(__f: Ptr<__policy_func_12>) -> Self = Self::new_copy_22);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorBool, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorBool, *const __policy_storage)>>) -> Self = Self::new_copy_23);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_13 as NewCopy: new_copy(__f: Ptr<__policy_func_13>) -> Self = Self::new_copy_24);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_14 as NewCopy: new_copy(__f: Ptr<__policy_func_14>) -> Self = Self::new_copy_25);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_15 as NewCopy: new_copy(__f: Ptr<__policy_func_15>) -> Self = Self::new_copy_26);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorI32Array, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorI32Array, *const __policy_storage)>>) -> Self = Self::new_copy_27);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorU8Array16, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorU8Array16, *const __policy_storage)>>) -> Self = Self::new_copy_28);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSimd128_2, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorSimd128_2, *const __policy_storage)>>) -> Self = Self::new_copy_29);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSimd128_3, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorSimd128_3, *const __policy_storage)>>) -> Self = Self::new_copy_30);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSimd128_4, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorSimd128_4, *const __policy_storage)>>) -> Self = Self::new_copy_31);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_17 as NewCopy: new_copy(__f: Ptr<__policy_func_17>) -> Self = Self::new_copy_32);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorStringPairValue, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorStringPairValue, *const __policy_storage)>>) -> Self = Self::new_copy_33);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_18 as NewCopy: new_copy(__f: Ptr<__policy_func_18>) -> Self = Self::new_copy_34);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_19 as NewCopy: new_copy(__f: Ptr<__policy_func_19>) -> Self = Self::new_copy_35);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_20 as NewCopy: new_copy(__f: Ptr<__policy_func_20>) -> Self = Self::new_copy_36);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_21 as NewCopy: new_copy(__f: Ptr<__policy_func_21>) -> Self = Self::new_copy_37);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_22 as NewCopy: new_copy(__f: Ptr<__policy_func_22>) -> Self = Self::new_copy_38);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_23 as NewCopy: new_copy(__f: Ptr<__policy_func_23>) -> Self = Self::new_copy_39);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_24 as NewCopy: new_copy(__f: Ptr<__policy_func_24>) -> Self = Self::new_copy_40);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_25 as NewCopy: new_copy(__f: Ptr<__policy_func_25>) -> Self = Self::new_copy_41);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_26 as NewCopy: new_copy(__f: Ptr<__policy_func_26>) -> Self = Self::new_copy_42);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_27 as NewCopy: new_copy(__f: Ptr<__policy_func_27>) -> Self = Self::new_copy_43);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_28 as NewCopy: new_copy(__f: Ptr<__policy_func_28>) -> Self = Self::new_copy_44);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_29 as NewCopy: new_copy(__f: Ptr<__policy_func_29>) -> Self = Self::new_copy_45);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_30 as NewCopy: new_copy(__f: Ptr<__policy_func_30>) -> Self = Self::new_copy_46);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_31 as NewCopy: new_copy(__f: Ptr<__policy_func_31>) -> Self = Self::new_copy_47);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_32 as NewCopy: new_copy(__f: Ptr<__policy_func_32>) -> Self = Self::new_copy_48);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorWasmOpcode, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorWasmOpcode, *const __policy_storage)>>) -> Self = Self::new_copy_49);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_33 as NewCopy: new_copy(__f: Ptr<__policy_func_33>) -> Self = Self::new_copy_50);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_34 as NewCopy: new_copy(__f: Ptr<__policy_func_34>) -> Self = Self::new_copy_51);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_35 as NewCopy: new_copy(__f: Ptr<__policy_func_35>) -> Self = Self::new_copy_52);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_36 as NewCopy: new_copy(__f: Ptr<__policy_func_36>) -> Self = Self::new_copy_53);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorGenericKind, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorGenericKind, *const __policy_storage)>>) -> Self = Self::new_copy_54);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorFunctionType, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorFunctionType, *const __policy_storage)>>) -> Self = Self::new_copy_55);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_37 as NewCopy: new_copy(__f: Ptr<__policy_func_37>) -> Self = Self::new_copy_56);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorValueVector, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorValueVector, *const __policy_storage)>>) -> Self = Self::new_copy_57);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)>>) -> Self = Self::new_copy_58);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)>>) -> Self = Self::new_copy_59);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)>>) -> Self = Self::new_copy_60);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorDriverActionSpec, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorDriverActionSpec, *const __policy_storage)>>) -> Self = Self::new_copy_61);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorEdgeSpec, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorEdgeSpec, *const __policy_storage)>>) -> Self = Self::new_copy_62);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSourceModuleSpec, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorSourceModuleSpec, *const __policy_storage)>>) -> Self = Self::new_copy_63);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorStmtSpec, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorStmtSpec, *const __policy_storage)>>) -> Self = Self::new_copy_64);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSyntheticModuleKind, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorSyntheticModuleKind, *const __policy_storage)>>) -> Self = Self::new_copy_65);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorFuzzBinopOp, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorFuzzBinopOp, *const __policy_storage)>>) -> Self = Self::new_copy_66);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorFieldType, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorFieldType, *const __policy_storage)>>) -> Self = Self::new_copy_67);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorModuleVector, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorModuleVector, *const __policy_storage)>>) -> Self = Self::new_copy_68);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorRecursionGroup, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorRecursionGroup, *const __policy_storage)>>) -> Self = Self::new_copy_69);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSubType, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorSubType, *const __policy_storage)>>) -> Self = Self::new_copy_70);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorValType, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut VectorValType, *const __policy_storage)>>) -> Self = Self::new_copy_71);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_38 as NewCopy: new_copy(__f: Ptr<__policy_func_38>) -> Self = Self::new_copy_72);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_39 as NewCopy: new_copy(__f: Ptr<__policy_func_39>) -> Self = Self::new_copy_73);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_40 as NewCopy: new_copy(__f: Ptr<__policy_func_40>) -> Self = Self::new_copy_74);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_41 as NewCopy: new_copy(__f: Ptr<__policy_func_41>) -> Self = Self::new_copy_75);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_42 as NewCopy: new_copy(__f: Ptr<__policy_func_42>) -> Self = Self::new_copy_76);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_43 as NewCopy: new_copy(__f: Ptr<__policy_func_43>) -> Self = Self::new_copy_77);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_44 as NewCopy: new_copy(__f: Ptr<__policy_func_44>) -> Self = Self::new_copy_78);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_45 as NewCopy: new_copy(__f: Ptr<__policy_func_45>) -> Self = Self::new_copy_79);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_46 as NewCopy: new_copy(__f: Ptr<__policy_func_46>) -> Self = Self::new_copy_80);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_47 as NewCopy: new_copy(__f: Ptr<__policy_func_47>) -> Self = Self::new_copy_81);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_48 as NewCopy: new_copy(__f: Ptr<__policy_func_48>) -> Self = Self::new_copy_82);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_49 as NewCopy: new_copy(__f: Ptr<__policy_func_49>) -> Self = Self::new_copy_83);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_50 as NewCopy: new_copy(__f: Ptr<__policy_func_50>) -> Self = Self::new_copy_84);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_51 as NewCopy: new_copy(__f: Ptr<__policy_func_51>) -> Self = Self::new_copy_85);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_52 as NewCopy: new_copy(__f: Ptr<__policy_func_52>) -> Self = Self::new_copy_86);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_53 as NewCopy: new_copy(__f: Ptr<__policy_func_53>) -> Self = Self::new_copy_87);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_54 as NewCopy: new_copy(__f: Ptr<__policy_func_54>) -> Self = Self::new_copy_88);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_55 as NewCopy: new_copy(__f: Ptr<__policy_func_55>) -> Self = Self::new_copy_89);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_56 as NewCopy: new_copy(__f: Ptr<__policy_func_56>) -> Self = Self::new_copy_90);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_57 as NewCopy: new_copy(__f: Ptr<__policy_func_57>) -> Self = Self::new_copy_91);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_58 as NewCopy: new_copy(__f: Ptr<__policy_func_58>) -> Self = Self::new_copy_93);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_59 as NewCopy: new_copy(__f: Ptr<__policy_func_59>) -> Self = Self::new_copy_94);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_60 as NewCopy: new_copy(__f: Ptr<__policy_func_60>) -> Self = Self::new_copy_96);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_61 as NewCopy: new_copy(__f: Ptr<__policy_func_61>) -> Self = Self::new_copy_97);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_62 as NewCopy: new_copy(__f: Ptr<__policy_func_62>) -> Self = Self::new_copy_99);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_63 as NewCopy: new_copy(__f: Ptr<__policy_func_63>) -> Self = Self::new_copy_100);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_64 as NewCopy: new_copy(__f: Ptr<__policy_func_64>) -> Self = Self::new_copy_101);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_65 as NewCopy: new_copy(__f: Ptr<__policy_func_65>) -> Self = Self::new_copy_102);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_66 as NewCopy: new_copy(__f: Ptr<__policy_func_66>) -> Self = Self::new_copy_103);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_67 as NewCopy: new_copy(__f: Ptr<__policy_func_67>) -> Self = Self::new_copy_104);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_68 as NewCopy: new_copy(__f: Ptr<__policy_func_68>) -> Self = Self::new_copy_105);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_69 as NewCopy: new_copy(__f: Ptr<__policy_func_69>) -> Self = Self::new_copy_106);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_70 as NewCopy: new_copy(__f: Ptr<__policy_func_70>) -> Self = Self::new_copy_107);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_71 as NewCopy: new_copy(__f: Ptr<__policy_func_71>) -> Self = Self::new_copy_108);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> u32> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> u32>>) -> Self = Self::new_copy_109);
#[cfg(feature = "tests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> usize> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> usize>>) -> Self = Self::new_copy_110);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as NewCopy_4: new_copy(__f: Ptr<__policy_func_74>) -> Self = Self::new_copy_111);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_75 as NewCopy_4: new_copy(__f: Ptr<__policy_func_75>) -> Self = Self::new_copy_112);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>> as NewCopy_3: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>>>) -> Self = Self::new_copy_113);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_76 as NewCopy_4: new_copy(__f: Ptr<__policy_func_76>) -> Self = Self::new_copy_114);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<BoolT>> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<BoolT>>>) -> Self = Self::new_copy_115);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>>>) -> Self = Self::new_copy_116);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_85 as NewCopy_3: new_copy(__f: Ptr<__policy_func_85>) -> Self = Self::new_copy_117);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Context>> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Context>>>) -> Self = Self::new_copy_118);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>>>) -> Self = Self::new_copy_119);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Name>> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Name>>>) -> Self = Self::new_copy_120);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>) -> Self = Self::new_copy_121);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Smi>> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Smi>>>) -> Self = Self::new_copy_122);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>>>) -> Self = Self::new_copy_123);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<TaggedIndex>> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<TaggedIndex>>>) -> Self = Self::new_copy_124);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>>>) -> Self = Self::new_copy_125);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<JSAny>> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<JSAny>>>) -> Self = Self::new_copy_126);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>>>) -> Self = Self::new_copy_127);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_97 as NewCopy_3: new_copy(__f: Ptr<__policy_func_97>) -> Self = Self::new_copy_128);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>>>) -> Self = Self::new_copy_129);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor> as NewCopy_3: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor>>) -> Self = Self::new_copy_130);
#[cfg(feature = "tests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Node, *const ObservableNodeState) -> i32> as NewCopy_4: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *const Node, *const ObservableNodeState) -> i32>>) -> Self = Self::new_copy_131);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node) -> Reduction> as NewCopy_3: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut Node) -> Reduction>>) -> Self = Self::new_copy_132);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut turbofan_types::Type) -> turbofan_types::Type> as NewCopy_3: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut turbofan_types::Type) -> turbofan_types::Type>>) -> Self = Self::new_copy_133);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut turbofan_types::Type, *mut turbofan_types::Type) -> turbofan_types::Type> as NewCopy_4: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut turbofan_types::Type, *mut turbofan_types::Type) -> turbofan_types::Type>>) -> Self = Self::new_copy_134);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> Type> as NewCopy_3: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> Type>>) -> Self = Self::new_copy_135);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*mut LocationReference, *const __policy_storage)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*mut LocationReference, *const __policy_storage)>>) -> Self = Self::new_copy_136);
#[cfg(feature = "benchmarks")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const State)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *const State)>>) -> Self = Self::new_copy_138);
#[cfg(feature = "tests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Node)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *const Node)>>) -> Self = Self::new_copy_139);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Graph)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *const Graph)>>) -> Self = Self::new_copy_140);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, i32)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, i32)>>) -> Self = Self::new_copy_141);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut GCConfig)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut GCConfig)>>) -> Self = Self::new_copy_142);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, f64)>>) -> Self = Self::new_copy_143);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_102 as NewCopy_5: new_copy(__f: Ptr<__policy_func_102>) -> Self = Self::new_copy_145);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_103 as NewCopy_5: new_copy(__f: Ptr<__policy_func_103>) -> Self = Self::new_copy_146);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_104 as NewCopy_6: new_copy(__f: Ptr<__policy_func_104>) -> Self = Self::new_copy_147);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut VariantWasmModuleObject)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut VariantWasmModuleObject)>>) -> Self = Self::new_copy_148);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, usize)>>) -> Self = Self::new_copy_149);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut CompiledWasmModule)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut CompiledWasmModule)>>) -> Self = Self::new_copy_150);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate, GCType, GCCallbackFlags)> as NewCopy_6: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate, GCType, GCCallbackFlags)>>) -> Self = Self::new_copy_151);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut MetaTableAccessor)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut MetaTableAccessor)>>) -> Self = Self::new_copy_152);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ParallelItem, *mut JobDelegate)> as NewCopy_5: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut ParallelItem, *mut JobDelegate)>>) -> Self = Self::new_copy_153);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle_2<Code>)> as NewCopy_5: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle_2<Code>)>>) -> Self = Self::new_copy_154);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Handle_2<NativeContext>)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut Handle_2<NativeContext>)>>) -> Self = Self::new_copy_155);
#[cfg(feature = "testing")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>>) -> Self = Self::new_copy_156);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)>>) -> Self = Self::new_copy_157);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_117 as NewCopy_5: new_copy(__f: Ptr<__policy_func_117>) -> Self = Self::new_copy_158);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject)> as NewCopy_6: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject)>>) -> Self = Self::new_copy_159);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>>) -> Self = Self::new_copy_160);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut Node)>>) -> Self = Self::new_copy_161);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut Node)> as NewCopy_5: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut Node)>>) -> Self = Self::new_copy_162);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut Node, u32)> as NewCopy_6: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut Node, u32)>>) -> Self = Self::new_copy_163);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_119 as NewCopy_7: new_copy(__f: Ptr<__policy_func_119>) -> Self = Self::new_copy_164);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)> as NewCopy_5: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>>) -> Self = Self::new_copy_165);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_120 as NewCopy_7: new_copy(__f: Ptr<__policy_func_120>) -> Self = Self::new_copy_166);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)>>) -> Self = Self::new_copy_167);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)>>) -> Self = Self::new_copy_168);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ast::Expression)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut ast::Expression)>>) -> Self = Self::new_copy_169);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)>>) -> Self = Self::new_copy_170);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)> as NewCopy: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)>>) -> Self = Self::new_copy_171);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> as NewCopy_5: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut rt::c_void, *mut string_view)>>) -> Self = Self::new_copy_172);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> *mut rt::c_void> as NewCopy_2: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> *mut rt::c_void>>) -> Self = Self::new_copy_173);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void> as NewCopy_4: new_copy(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>>) -> Self = Self::new_copy_174);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_2 as NewMove_2: new_move(__f: Ptr<__policy_func_2>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Flags<i32, i32, i32>) -> bool> as NewMove_2: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *const Flags<i32, i32, i32>) -> bool>>) -> Self = Self::new_move_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Graph) -> bool> as NewMove_2: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *const Graph) -> bool>>) -> Self = Self::new_move_3);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> bool> as NewMove_2: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> bool>>) -> Self = Self::new_move_4);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_12 as NewMove: new_move(__f: Ptr<__policy_func_12>) -> Self = Self::new_move_5);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorBool, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorBool, *const __policy_storage)>>) -> Self = Self::new_move_6);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_13 as NewMove: new_move(__f: Ptr<__policy_func_13>) -> Self = Self::new_move_7);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_14 as NewMove: new_move(__f: Ptr<__policy_func_14>) -> Self = Self::new_move_8);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_15 as NewMove: new_move(__f: Ptr<__policy_func_15>) -> Self = Self::new_move_9);
#[cfg(feature = "redline")]
rt::forward!(__policy_func_16 as NewMove: new_move(__f: Ptr<__policy_func_16>) -> Self = Self::new_move_10);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorI32Array, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorI32Array, *const __policy_storage)>>) -> Self = Self::new_move_11);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorU8Array16, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorU8Array16, *const __policy_storage)>>) -> Self = Self::new_move_12);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSimd128_2, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorSimd128_2, *const __policy_storage)>>) -> Self = Self::new_move_13);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSimd128_3, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorSimd128_3, *const __policy_storage)>>) -> Self = Self::new_move_14);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSimd128_4, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorSimd128_4, *const __policy_storage)>>) -> Self = Self::new_move_15);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_17 as NewMove: new_move(__f: Ptr<__policy_func_17>) -> Self = Self::new_move_16);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorStringPairValue, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorStringPairValue, *const __policy_storage)>>) -> Self = Self::new_move_17);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_18 as NewMove: new_move(__f: Ptr<__policy_func_18>) -> Self = Self::new_move_18);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_19 as NewMove: new_move(__f: Ptr<__policy_func_19>) -> Self = Self::new_move_19);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_20 as NewMove: new_move(__f: Ptr<__policy_func_20>) -> Self = Self::new_move_20);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_21 as NewMove: new_move(__f: Ptr<__policy_func_21>) -> Self = Self::new_move_21);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_22 as NewMove: new_move(__f: Ptr<__policy_func_22>) -> Self = Self::new_move_22);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_23 as NewMove: new_move(__f: Ptr<__policy_func_23>) -> Self = Self::new_move_23);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_24 as NewMove: new_move(__f: Ptr<__policy_func_24>) -> Self = Self::new_move_24);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_25 as NewMove: new_move(__f: Ptr<__policy_func_25>) -> Self = Self::new_move_25);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_26 as NewMove: new_move(__f: Ptr<__policy_func_26>) -> Self = Self::new_move_26);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_27 as NewMove: new_move(__f: Ptr<__policy_func_27>) -> Self = Self::new_move_27);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_28 as NewMove: new_move(__f: Ptr<__policy_func_28>) -> Self = Self::new_move_28);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_29 as NewMove: new_move(__f: Ptr<__policy_func_29>) -> Self = Self::new_move_29);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_30 as NewMove: new_move(__f: Ptr<__policy_func_30>) -> Self = Self::new_move_30);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_31 as NewMove: new_move(__f: Ptr<__policy_func_31>) -> Self = Self::new_move_31);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_32 as NewMove: new_move(__f: Ptr<__policy_func_32>) -> Self = Self::new_move_32);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorWasmOpcode, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorWasmOpcode, *const __policy_storage)>>) -> Self = Self::new_move_33);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_33 as NewMove: new_move(__f: Ptr<__policy_func_33>) -> Self = Self::new_move_34);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_34 as NewMove: new_move(__f: Ptr<__policy_func_34>) -> Self = Self::new_move_35);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_35 as NewMove: new_move(__f: Ptr<__policy_func_35>) -> Self = Self::new_move_36);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_36 as NewMove: new_move(__f: Ptr<__policy_func_36>) -> Self = Self::new_move_37);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorGenericKind, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorGenericKind, *const __policy_storage)>>) -> Self = Self::new_move_38);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorFunctionType, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorFunctionType, *const __policy_storage)>>) -> Self = Self::new_move_39);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_37 as NewMove: new_move(__f: Ptr<__policy_func_37>) -> Self = Self::new_move_40);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorValueVector, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorValueVector, *const __policy_storage)>>) -> Self = Self::new_move_41);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)>>) -> Self = Self::new_move_42);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)>>) -> Self = Self::new_move_43);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)>>) -> Self = Self::new_move_44);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorDriverActionSpec, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorDriverActionSpec, *const __policy_storage)>>) -> Self = Self::new_move_45);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorEdgeSpec, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorEdgeSpec, *const __policy_storage)>>) -> Self = Self::new_move_46);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSourceModuleSpec, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorSourceModuleSpec, *const __policy_storage)>>) -> Self = Self::new_move_47);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorStmtSpec, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorStmtSpec, *const __policy_storage)>>) -> Self = Self::new_move_48);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSyntheticModuleKind, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorSyntheticModuleKind, *const __policy_storage)>>) -> Self = Self::new_move_49);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorFuzzBinopOp, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorFuzzBinopOp, *const __policy_storage)>>) -> Self = Self::new_move_50);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorFieldType, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorFieldType, *const __policy_storage)>>) -> Self = Self::new_move_51);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorModuleVector, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorModuleVector, *const __policy_storage)>>) -> Self = Self::new_move_52);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorRecursionGroup, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorRecursionGroup, *const __policy_storage)>>) -> Self = Self::new_move_53);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSubType, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorSubType, *const __policy_storage)>>) -> Self = Self::new_move_54);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorValType, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut VectorValType, *const __policy_storage)>>) -> Self = Self::new_move_55);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_38 as NewMove: new_move(__f: Ptr<__policy_func_38>) -> Self = Self::new_move_56);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_39 as NewMove: new_move(__f: Ptr<__policy_func_39>) -> Self = Self::new_move_57);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_40 as NewMove: new_move(__f: Ptr<__policy_func_40>) -> Self = Self::new_move_58);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_41 as NewMove: new_move(__f: Ptr<__policy_func_41>) -> Self = Self::new_move_59);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_42 as NewMove: new_move(__f: Ptr<__policy_func_42>) -> Self = Self::new_move_60);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_43 as NewMove: new_move(__f: Ptr<__policy_func_43>) -> Self = Self::new_move_61);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_44 as NewMove: new_move(__f: Ptr<__policy_func_44>) -> Self = Self::new_move_62);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_45 as NewMove: new_move(__f: Ptr<__policy_func_45>) -> Self = Self::new_move_63);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_46 as NewMove: new_move(__f: Ptr<__policy_func_46>) -> Self = Self::new_move_64);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_47 as NewMove: new_move(__f: Ptr<__policy_func_47>) -> Self = Self::new_move_65);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_48 as NewMove: new_move(__f: Ptr<__policy_func_48>) -> Self = Self::new_move_66);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_49 as NewMove: new_move(__f: Ptr<__policy_func_49>) -> Self = Self::new_move_67);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_50 as NewMove: new_move(__f: Ptr<__policy_func_50>) -> Self = Self::new_move_68);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_51 as NewMove: new_move(__f: Ptr<__policy_func_51>) -> Self = Self::new_move_69);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_52 as NewMove: new_move(__f: Ptr<__policy_func_52>) -> Self = Self::new_move_70);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_53 as NewMove: new_move(__f: Ptr<__policy_func_53>) -> Self = Self::new_move_71);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_54 as NewMove: new_move(__f: Ptr<__policy_func_54>) -> Self = Self::new_move_72);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_55 as NewMove: new_move(__f: Ptr<__policy_func_55>) -> Self = Self::new_move_73);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_56 as NewMove: new_move(__f: Ptr<__policy_func_56>) -> Self = Self::new_move_74);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_57 as NewMove: new_move(__f: Ptr<__policy_func_57>) -> Self = Self::new_move_75);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_58 as NewMove: new_move(__f: Ptr<__policy_func_58>) -> Self = Self::new_move_77);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_59 as NewMove: new_move(__f: Ptr<__policy_func_59>) -> Self = Self::new_move_78);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_60 as NewMove: new_move(__f: Ptr<__policy_func_60>) -> Self = Self::new_move_80);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_61 as NewMove: new_move(__f: Ptr<__policy_func_61>) -> Self = Self::new_move_81);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_62 as NewMove: new_move(__f: Ptr<__policy_func_62>) -> Self = Self::new_move_83);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_63 as NewMove: new_move(__f: Ptr<__policy_func_63>) -> Self = Self::new_move_84);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_64 as NewMove: new_move(__f: Ptr<__policy_func_64>) -> Self = Self::new_move_85);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_65 as NewMove: new_move(__f: Ptr<__policy_func_65>) -> Self = Self::new_move_86);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_66 as NewMove: new_move(__f: Ptr<__policy_func_66>) -> Self = Self::new_move_87);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_67 as NewMove: new_move(__f: Ptr<__policy_func_67>) -> Self = Self::new_move_88);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_68 as NewMove: new_move(__f: Ptr<__policy_func_68>) -> Self = Self::new_move_89);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_69 as NewMove: new_move(__f: Ptr<__policy_func_69>) -> Self = Self::new_move_90);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_70 as NewMove: new_move(__f: Ptr<__policy_func_70>) -> Self = Self::new_move_91);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_71 as NewMove: new_move(__f: Ptr<__policy_func_71>) -> Self = Self::new_move_92);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> usize> as NewMove_3: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> usize>>) -> Self = Self::new_move_93);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as NewMove_4: new_move(__f: Ptr<__policy_func_74>) -> Self = Self::new_move_94);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_75 as NewMove_4: new_move(__f: Ptr<__policy_func_75>) -> Self = Self::new_move_95);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>> as NewMove_2: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>>>) -> Self = Self::new_move_96);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_76 as NewMove_4: new_move(__f: Ptr<__policy_func_76>) -> Self = Self::new_move_97);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Name>> as NewMove_3: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Name>>>) -> Self = Self::new_move_98);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as NewMove_3: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>>>) -> Self = Self::new_move_99);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Smi>> as NewMove_3: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<Smi>>>) -> Self = Self::new_move_100);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<JSAny>> as NewMove_3: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage) -> TNode<JSAny>>>) -> Self = Self::new_move_101);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node) -> Reduction> as NewMove_2: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut Node) -> Reduction>>) -> Self = Self::new_move_102);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*mut LocationReference, *const __policy_storage)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*mut LocationReference, *const __policy_storage)>>) -> Self = Self::new_move_103);
#[cfg(feature = "benchmarks")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const State)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *const State)>>) -> Self = Self::new_move_105);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)>>) -> Self = Self::new_move_106);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, f64)>>) -> Self = Self::new_move_107);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut shared_ptr<NativeModule>)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut shared_ptr<NativeModule>)>>) -> Self = Self::new_move_109);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut CompiledWasmModule)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut CompiledWasmModule)>>) -> Self = Self::new_move_110);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ParallelItem, *mut JobDelegate)> as NewMove_5: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut ParallelItem, *mut JobDelegate)>>) -> Self = Self::new_move_111);
#[cfg(feature = "testing")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)> as NewMove: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)>>) -> Self = Self::new_move_112);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction)> as NewMove_5: new_move(__f: Ptr<__policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction)>>) -> Self = Self::new_move_113);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> bool> as Destroy_3: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const i8) -> bool> as Destroy_2: destroy(&self) = Self::destroy_2);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const FakeComponent) -> bool> as Destroy_2: destroy(&self) = Self::destroy_3);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Generator) -> bool> as Destroy_2: destroy(&self) = Self::destroy_4);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Mutator) -> bool> as Destroy_2: destroy(&self) = Self::destroy_5);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Program) -> bool> as Destroy_2: destroy(&self) = Self::destroy_6);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const string) -> bool> as Destroy_2: destroy(&self) = Self::destroy_7);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_2 as Destroy_2: destroy(&self) = Self::destroy_8);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Flags<i32, i32, i32>) -> bool> as Destroy_2: destroy(&self) = Self::destroy_9);
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const MemoryRegion) -> bool> as Destroy_2: destroy(&self) = Self::destroy_10);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Graph) -> bool> as Destroy_2: destroy(&self) = Self::destroy_11);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, i32) -> bool> as Destroy_2: destroy(&self) = Self::destroy_12);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut crate::experimental::redline::fast::ast::Node) -> bool> as Destroy_2: destroy(&self) = Self::destroy_13);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_4 as Destroy_7: destroy(&self) = Self::destroy_14);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut string_view) -> bool> as Destroy_2: destroy(&self) = Self::destroy_15);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> bool> as Destroy_2: destroy(&self) = Self::destroy_16);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_5 as Destroy_2: destroy(&self) = Self::destroy_17);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_6 as Destroy_7: destroy(&self) = Self::destroy_18);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, InstanceType) -> bool> as Destroy_2: destroy(&self) = Self::destroy_19);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u8) -> bool> as Destroy_2: destroy(&self) = Self::destroy_20);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TaggedHeapObject) -> bool> as Destroy_2: destroy(&self) = Self::destroy_21);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TopLevelLiveRange) -> bool> as Destroy_2: destroy(&self) = Self::destroy_23);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> *const i8> as Destroy_3: destroy(&self) = Self::destroy_24);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<OrderedHashMap>> as Destroy_3: destroy(&self) = Self::destroy_25);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<OrderedHashSet>> as Destroy_3: destroy(&self) = Self::destroy_26);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> f64> as Destroy_3: destroy(&self) = Self::destroy_27);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64> as Destroy_5: destroy(&self) = Self::destroy_28);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f32) -> f64> as Destroy_2: destroy(&self) = Self::destroy_29);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_7 as Destroy_9: destroy(&self) = Self::destroy_30);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, isize) -> f64> as Destroy_2: destroy(&self) = Self::destroy_31);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> f32> as Destroy_3: destroy(&self) = Self::destroy_32);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f32, f32) -> f32> as Destroy_5: destroy(&self) = Self::destroy_33);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> i32> as Destroy_3: destroy(&self) = Self::destroy_34);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, i32) -> i32> as Destroy_2: destroy(&self) = Self::destroy_35);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, i32, i32) -> i32> as Destroy_5: destroy(&self) = Self::destroy_36);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_8 as Destroy_7: destroy(&self) = Self::destroy_37);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> isize> as Destroy_3: destroy(&self) = Self::destroy_38);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64) -> isize> as Destroy_2: destroy(&self) = Self::destroy_39);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, isize) -> isize> as Destroy_2: destroy(&self) = Self::destroy_40);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_9 as Destroy_7: destroy(&self) = Self::destroy_41);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, i16, i16) -> i16> as Destroy_5: destroy(&self) = Self::destroy_42);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> optional_2<EmbedderStackState>> as Destroy_3: destroy(&self) = Self::destroy_43);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> optional_2<i32>> as Destroy_3: destroy(&self) = Self::destroy_44);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_10 as Destroy_2: destroy(&self) = Self::destroy_45);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)> as Destroy_4: destroy(&self) = Self::destroy_46);
#[cfg(feature = "benchmarks")]
rt::forward!(__policy_func_11 as Destroy_2: destroy(&self) = Self::destroy_47);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_12 as Destroy: destroy(&self) = Self::destroy_48);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorBool, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_49);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_13 as Destroy: destroy(&self) = Self::destroy_50);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_14 as Destroy: destroy(&self) = Self::destroy_51);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_15 as Destroy: destroy(&self) = Self::destroy_52);
#[cfg(feature = "redline")]
rt::forward!(__policy_func_16 as Destroy: destroy(&self) = Self::destroy_53);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorI32Array, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_54);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorU8Array16, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_55);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSimd128_2, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_56);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSimd128_3, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_57);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSimd128_4, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_58);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_17 as Destroy: destroy(&self) = Self::destroy_59);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorStringPairValue, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_60);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_18 as Destroy: destroy(&self) = Self::destroy_61);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_19 as Destroy: destroy(&self) = Self::destroy_62);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_20 as Destroy: destroy(&self) = Self::destroy_63);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_21 as Destroy: destroy(&self) = Self::destroy_64);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_22 as Destroy: destroy(&self) = Self::destroy_65);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_23 as Destroy: destroy(&self) = Self::destroy_66);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_24 as Destroy: destroy(&self) = Self::destroy_67);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_25 as Destroy: destroy(&self) = Self::destroy_68);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_26 as Destroy: destroy(&self) = Self::destroy_69);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_27 as Destroy: destroy(&self) = Self::destroy_70);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_28 as Destroy: destroy(&self) = Self::destroy_71);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_29 as Destroy: destroy(&self) = Self::destroy_72);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_30 as Destroy: destroy(&self) = Self::destroy_73);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_31 as Destroy: destroy(&self) = Self::destroy_74);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_32 as Destroy: destroy(&self) = Self::destroy_75);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorWasmOpcode, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_76);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_33 as Destroy: destroy(&self) = Self::destroy_77);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_34 as Destroy: destroy(&self) = Self::destroy_78);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_35 as Destroy: destroy(&self) = Self::destroy_79);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_36 as Destroy: destroy(&self) = Self::destroy_80);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorGenericKind, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_81);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorFunctionType, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_82);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_37 as Destroy: destroy(&self) = Self::destroy_83);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorValueVector, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_84);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_85);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_86);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_87);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorDriverActionSpec, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_88);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorEdgeSpec, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_89);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSourceModuleSpec, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_90);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorStmtSpec, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_91);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSyntheticModuleKind, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_92);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorFuzzBinopOp, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_93);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorFieldType, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_94);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorModuleVector, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_95);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorRecursionGroup, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_96);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSubType, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_97);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorValType, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_98);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_38 as Destroy: destroy(&self) = Self::destroy_99);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_39 as Destroy: destroy(&self) = Self::destroy_100);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_40 as Destroy: destroy(&self) = Self::destroy_101);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_41 as Destroy: destroy(&self) = Self::destroy_102);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_42 as Destroy: destroy(&self) = Self::destroy_103);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_43 as Destroy: destroy(&self) = Self::destroy_104);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_44 as Destroy: destroy(&self) = Self::destroy_105);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_45 as Destroy: destroy(&self) = Self::destroy_106);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_46 as Destroy: destroy(&self) = Self::destroy_107);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_47 as Destroy: destroy(&self) = Self::destroy_108);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_48 as Destroy: destroy(&self) = Self::destroy_109);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_49 as Destroy: destroy(&self) = Self::destroy_110);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_50 as Destroy: destroy(&self) = Self::destroy_111);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_51 as Destroy: destroy(&self) = Self::destroy_112);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_52 as Destroy: destroy(&self) = Self::destroy_113);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_53 as Destroy: destroy(&self) = Self::destroy_114);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_54 as Destroy: destroy(&self) = Self::destroy_115);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_55 as Destroy: destroy(&self) = Self::destroy_116);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_56 as Destroy: destroy(&self) = Self::destroy_117);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_57 as Destroy: destroy(&self) = Self::destroy_118);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_58 as Destroy: destroy(&self) = Self::destroy_120);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_59 as Destroy: destroy(&self) = Self::destroy_121);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_60 as Destroy: destroy(&self) = Self::destroy_123);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_61 as Destroy: destroy(&self) = Self::destroy_124);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_62 as Destroy: destroy(&self) = Self::destroy_126);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_63 as Destroy: destroy(&self) = Self::destroy_127);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_64 as Destroy: destroy(&self) = Self::destroy_128);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_65 as Destroy: destroy(&self) = Self::destroy_129);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_66 as Destroy: destroy(&self) = Self::destroy_130);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_67 as Destroy: destroy(&self) = Self::destroy_131);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_68 as Destroy: destroy(&self) = Self::destroy_132);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_69 as Destroy: destroy(&self) = Self::destroy_133);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_70 as Destroy: destroy(&self) = Self::destroy_134);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_71 as Destroy: destroy(&self) = Self::destroy_135);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut ResultDuration, *const __policy_storage, *mut string_view)> as Destroy_4: destroy(&self) = Self::destroy_136);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut ResultDuration, *const __policy_storage, *mut u16string_view)> as Destroy_4: destroy(&self) = Self::destroy_137);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut ResultInstant, *const __policy_storage, *mut string_view)> as Destroy_4: destroy(&self) = Self::destroy_138);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut ResultInstant, *const __policy_storage, *mut u16string_view)> as Destroy_4: destroy(&self) = Self::destroy_139);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut string_view)> as Destroy_4: destroy(&self) = Self::destroy_140);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut u16string_view)> as Destroy_4: destroy(&self) = Self::destroy_141);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut ResultParsedDateTime, *const __policy_storage, *mut string_view)> as Destroy_4: destroy(&self) = Self::destroy_142);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut ResultParsedDateTime, *const __policy_storage, *mut u16string_view)> as Destroy_4: destroy(&self) = Self::destroy_143);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut ResultParsedZonedDateTime, *const __policy_storage, *mut string_view)> as Destroy_4: destroy(&self) = Self::destroy_144);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut ResultParsedZonedDateTime, *const __policy_storage, *mut u16string_view)> as Destroy_4: destroy(&self) = Self::destroy_145);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut ResultPlainTime, *const __policy_storage, *mut string_view)> as Destroy_4: destroy(&self) = Self::destroy_146);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*mut ResultPlainTime, *const __policy_storage, *mut u16string_view)> as Destroy_4: destroy(&self) = Self::destroy_147);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_72 as Destroy_4: destroy(&self) = Self::destroy_148);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_73 as Destroy_4: destroy(&self) = Self::destroy_149);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> u32> as Destroy_3: destroy(&self) = Self::destroy_150);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u32, u32) -> u32> as Destroy_5: destroy(&self) = Self::destroy_151);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> usize> as Destroy_3: destroy(&self) = Self::destroy_152);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize) -> usize> as Destroy_2: destroy(&self) = Self::destroy_153);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u16, u16) -> u16> as Destroy_5: destroy(&self) = Self::destroy_154);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_74 as Destroy_5: destroy(&self) = Self::destroy_155);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_75 as Destroy_5: destroy(&self) = Self::destroy_156);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> MaybeLocal<v8_object::Object>> as Destroy_2: destroy(&self) = Self::destroy_157);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_76 as Destroy_5: destroy(&self) = Self::destroy_158);
#[cfg(feature = "tests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> MaybeLocal<Value>> as Destroy_3: destroy(&self) = Self::destroy_159);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Float32) -> Float32> as Destroy_2: destroy(&self) = Self::destroy_160);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Float64) -> Float64> as Destroy_2: destroy(&self) = Self::destroy_161);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func_77 as Destroy_5: destroy(&self) = Self::destroy_162);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> Handle<Object>> as Destroy_3: destroy(&self) = Self::destroy_163);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func_78 as Destroy_5: destroy(&self) = Self::destroy_164);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func_79 as Destroy_5: destroy(&self) = Self::destroy_165);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func_80 as Destroy_5: destroy(&self) = Self::destroy_166);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_81 as Destroy_5: destroy(&self) = Self::destroy_167);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_82 as Destroy_5: destroy(&self) = Self::destroy_168);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_83 as Destroy_2: destroy(&self) = Self::destroy_169);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<BoolT>> as Destroy_3: destroy(&self) = Self::destroy_170);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_84 as Destroy_2: destroy(&self) = Self::destroy_171);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>> as Destroy_3: destroy(&self) = Self::destroy_172);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_85 as Destroy_2: destroy(&self) = Self::destroy_173);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Context>> as Destroy_3: destroy(&self) = Self::destroy_174);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<FeedbackVector>> as Destroy_3: destroy(&self) = Self::destroy_175);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<FixedArray>> as Destroy_3: destroy(&self) = Self::destroy_176);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Float64T>> as Destroy_3: destroy(&self) = Self::destroy_177);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_86 as Destroy_2: destroy(&self) = Self::destroy_178);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_87 as Destroy_5: destroy(&self) = Self::destroy_179);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<HeapObject>> as Destroy_3: destroy(&self) = Self::destroy_180);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_88 as Destroy_5: destroy(&self) = Self::destroy_181);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Int32T>> as Destroy_3: destroy(&self) = Self::destroy_182);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<IntPtrT>> as Destroy_3: destroy(&self) = Self::destroy_183);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<JSObject>> as Destroy_3: destroy(&self) = Self::destroy_184);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<JSReceiver>> as Destroy_3: destroy(&self) = Self::destroy_185);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Name>> as Destroy_3: destroy(&self) = Self::destroy_186);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func_89 as Destroy_5: destroy(&self) = Self::destroy_187);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> as Destroy_3: destroy(&self) = Self::destroy_188);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_90 as Destroy_2: destroy(&self) = Self::destroy_189);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_91 as Destroy_7: destroy(&self) = Self::destroy_190);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func_92 as Destroy_5: destroy(&self) = Self::destroy_191);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func_93 as Destroy_5: destroy(&self) = Self::destroy_192);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func_94 as Destroy_5: destroy(&self) = Self::destroy_193);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Smi>> as Destroy_3: destroy(&self) = Self::destroy_194);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> as Destroy_3: destroy(&self) = Self::destroy_195);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<TaggedIndex>> as Destroy_3: destroy(&self) = Self::destroy_196);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Uint16T>> as Destroy_3: destroy(&self) = Self::destroy_197);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Uint32T>> as Destroy_3: destroy(&self) = Self::destroy_198);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> as Destroy_3: destroy(&self) = Self::destroy_199);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<JSAny>> as Destroy_3: destroy(&self) = Self::destroy_200);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_95 as Destroy_7: destroy(&self) = Self::destroy_201);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> as Destroy_3: destroy(&self) = Self::destroy_202);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_96 as Destroy_9: destroy(&self) = Self::destroy_203);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_97 as Destroy_2: destroy(&self) = Self::destroy_204);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_98 as Destroy_3: destroy(&self) = Self::destroy_205);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>> as Destroy_3: destroy(&self) = Self::destroy_206);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, i32) -> TaggedSmi> as Destroy_2: destroy(&self) = Self::destroy_207);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor> as Destroy_2: destroy(&self) = Self::destroy_208);
#[cfg(feature = "tests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Node, *const ObservableNodeState) -> i32> as Destroy_5: destroy(&self) = Self::destroy_209);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node) -> Reduction> as Destroy_2: destroy(&self) = Self::destroy_210);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut turbofan_types::Type) -> turbofan_types::Type> as Destroy_2: destroy(&self) = Self::destroy_211);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut turbofan_types::Type, *mut turbofan_types::Type) -> turbofan_types::Type> as Destroy_5: destroy(&self) = Self::destroy_212);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> Type> as Destroy_2: destroy(&self) = Self::destroy_213);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> as Destroy_3: destroy(&self) = Self::destroy_214);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> *mut BasicBlock> as Destroy_3: destroy(&self) = Self::destroy_215);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*mut LocationReference, *const __policy_storage)> as Destroy: destroy(&self) = Self::destroy_216);
#[cfg(feature = "shell")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> u8> as Destroy_3: destroy(&self) = Self::destroy_217);
#[cfg(feature = "benchmarks")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const State)> as Destroy: destroy(&self) = Self::destroy_219);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const i32, bool)> as Destroy_4: destroy(&self) = Self::destroy_221);
#[cfg(feature = "redline")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Scope, i32)> as Destroy_4: destroy(&self) = Self::destroy_222);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)> as Destroy: destroy(&self) = Self::destroy_223);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const ParseInfo, *mut DeclarationScope)> as Destroy_4: destroy(&self) = Self::destroy_224);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const FlatSubject)> as Destroy: destroy(&self) = Self::destroy_225);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_100 as Destroy_6: destroy(&self) = Self::destroy_226);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const RegexParser)> as Destroy: destroy(&self) = Self::destroy_227);
#[cfg(feature = "tests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Node)> as Destroy: destroy(&self) = Self::destroy_228);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const Graph)> as Destroy: destroy(&self) = Self::destroy_229);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, i32)> as Destroy: destroy(&self) = Self::destroy_230);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut GCConfig)> as Destroy: destroy(&self) = Self::destroy_231);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64)> as Destroy: destroy(&self) = Self::destroy_232);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_101 as Destroy_8: destroy(&self) = Self::destroy_234);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ostream)> as Destroy: destroy(&self) = Self::destroy_235);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)> as Destroy_6: destroy(&self) = Self::destroy_236);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut shared_ptr<NativeModule>)> as Destroy: destroy(&self) = Self::destroy_237);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_102 as Destroy_4: destroy(&self) = Self::destroy_238);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_103 as Destroy_4: destroy(&self) = Self::destroy_239);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_104 as Destroy_6: destroy(&self) = Self::destroy_240);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut VariantWasmModuleObject)> as Destroy: destroy(&self) = Self::destroy_241);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize)> as Destroy: destroy(&self) = Self::destroy_242);
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize, usize)> as Destroy_4: destroy(&self) = Self::destroy_243);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut CompiledWasmModule)> as Destroy: destroy(&self) = Self::destroy_244);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate, GCType, GCCallbackFlags)> as Destroy_6: destroy(&self) = Self::destroy_245);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func_105 as Destroy_4: destroy(&self) = Self::destroy_246);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ModuleCachingInterface)> as Destroy: destroy(&self) = Self::destroy_247);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut MetaTableAccessor)> as Destroy: destroy(&self) = Self::destroy_248);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ParallelItem, *mut JobDelegate)> as Destroy_4: destroy(&self) = Self::destroy_249);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ArrayBuiltinsAssembler)> as Destroy: destroy(&self) = Self::destroy_250);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle_2<Code>)> as Destroy_4: destroy(&self) = Self::destroy_251);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u8)> as Destroy: destroy(&self) = Self::destroy_252);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u8, i32, i32)> as Destroy_6: destroy(&self) = Self::destroy_253);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u8, u8)> as Destroy_4: destroy(&self) = Self::destroy_254);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Handle_2<DebugInfo>)> as Destroy: destroy(&self) = Self::destroy_255);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Handle_2<NativeContext>)> as Destroy: destroy(&self) = Self::destroy_256);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_106 as Destroy_8: destroy(&self) = Self::destroy_257);
#[cfg(feature = "testing")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut InspectorIsolateData)> as Destroy: destroy(&self) = Self::destroy_258);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut PromiseHandler)> as Destroy: destroy(&self) = Self::destroy_259);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)> as Destroy_4: destroy(&self) = Self::destroy_260);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u8, *mut TNode<IntPtrT>)> as Destroy_4: destroy(&self) = Self::destroy_261);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Code>)> as Destroy: destroy(&self) = Self::destroy_262);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_107 as Destroy_6: destroy(&self) = Self::destroy_263);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_108 as Destroy_4: destroy(&self) = Self::destroy_264);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> as Destroy: destroy(&self) = Self::destroy_265);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_109 as Destroy_4: destroy(&self) = Self::destroy_266);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_110 as Destroy_4: destroy(&self) = Self::destroy_267);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_111 as Destroy_8: destroy(&self) = Self::destroy_268);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)> as Destroy: destroy(&self) = Self::destroy_269);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>, *mut CodeAssemblerLabel)> as Destroy_4: destroy(&self) = Self::destroy_270);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_112 as Destroy_6: destroy(&self) = Self::destroy_271);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_113 as Destroy_4: destroy(&self) = Self::destroy_272);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_114 as Destroy_4: destroy(&self) = Self::destroy_273);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<RawPtrT>)> as Destroy: destroy(&self) = Self::destroy_274);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Smi>)> as Destroy: destroy(&self) = Self::destroy_275);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<UintPtrT>)> as Destroy: destroy(&self) = Self::destroy_276);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_115 as Destroy_10: destroy(&self) = Self::destroy_277);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func_116 as Destroy_10: destroy(&self) = Self::destroy_278);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<JSAny>)> as Destroy: destroy(&self) = Self::destroy_279);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)> as Destroy: destroy(&self) = Self::destroy_280);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_117 as Destroy_4: destroy(&self) = Self::destroy_281);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<FixedArray>)> as Destroy: destroy(&self) = Self::destroy_282);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject)> as Destroy_6: destroy(&self) = Self::destroy_283);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)> as Destroy: destroy(&self) = Self::destroy_284);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_118 as Destroy_6: destroy(&self) = Self::destroy_285);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel)> as Destroy_4: destroy(&self) = Self::destroy_286);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> as Destroy: destroy(&self) = Self::destroy_287);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node)> as Destroy: destroy(&self) = Self::destroy_288);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction)> as Destroy_4: destroy(&self) = Self::destroy_289);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut Node)> as Destroy_4: destroy(&self) = Self::destroy_290);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut Node, u32)> as Destroy_6: destroy(&self) = Self::destroy_291);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_119 as Destroy_8: destroy(&self) = Self::destroy_292);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)> as Destroy_4: destroy(&self) = Self::destroy_293);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_120 as Destroy_8: destroy(&self) = Self::destroy_294);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<CSATestRunner>)> as Destroy: destroy(&self) = Self::destroy_296);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut TestSequence<RuntimeTestRunner>)> as Destroy: destroy(&self) = Self::destroy_297);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut ast::Expression)> as Destroy: destroy(&self) = Self::destroy_298);
#[cfg(feature = "torque_base")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> as Destroy: destroy(&self) = Self::destroy_299);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)> as Destroy: destroy(&self) = Self::destroy_300);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut InspectedContext)> as Destroy: destroy(&self) = Self::destroy_301);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)> as Destroy: destroy(&self) = Self::destroy_302);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> as Destroy_4: destroy(&self) = Self::destroy_303);
#[cfg(feature = "cctest")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage) -> *mut rt::c_void> as Destroy_3: destroy(&self) = Self::destroy_304);
#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void> as Destroy_5: destroy(&self) = Self::destroy_305);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize) -> *mut rt::c_void> as Destroy_2: destroy(&self) = Self::destroy_306);

pub trait Assign: Sized {
    unsafe fn assign(&self, p1: Ptr<rt::c_void>) -> Ptr<Self>;
}

#[cfg(feature = "unittests")]
rt::forward!(__policy_func_12 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_12> = Self::assign_2);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorBool, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorBool, *const __policy_storage)>> = Self::assign_3);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_13 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_13> = Self::assign_4);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_14 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_14> = Self::assign_5);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_15 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_15> = Self::assign_6);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorI32Array, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorI32Array, *const __policy_storage)>> = Self::assign_7);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorU8Array16, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorU8Array16, *const __policy_storage)>> = Self::assign_8);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSimd128_2, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorSimd128_2, *const __policy_storage)>> = Self::assign_9);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSimd128_3, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorSimd128_3, *const __policy_storage)>> = Self::assign_10);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSimd128_4, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorSimd128_4, *const __policy_storage)>> = Self::assign_11);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_17 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_17> = Self::assign_12);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorStringPairValue, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorStringPairValue, *const __policy_storage)>> = Self::assign_13);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_18 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_18> = Self::assign_14);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_19 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_19> = Self::assign_15);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_20 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_20> = Self::assign_16);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_21 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_21> = Self::assign_17);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_22 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_22> = Self::assign_18);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_23 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_23> = Self::assign_19);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_24 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_24> = Self::assign_20);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_25 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_25> = Self::assign_21);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_26 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_26> = Self::assign_22);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_27 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_27> = Self::assign_23);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_28 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_28> = Self::assign_24);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_29 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_29> = Self::assign_25);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_30 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_30> = Self::assign_26);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_31 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_31> = Self::assign_27);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_32 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_32> = Self::assign_28);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorWasmOpcode, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorWasmOpcode, *const __policy_storage)>> = Self::assign_29);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_33 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_33> = Self::assign_30);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_34 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_34> = Self::assign_31);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_35 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_35> = Self::assign_32);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_36 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_36> = Self::assign_33);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorGenericKind, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorGenericKind, *const __policy_storage)>> = Self::assign_34);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorFunctionType, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorFunctionType, *const __policy_storage)>> = Self::assign_35);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_37 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_37> = Self::assign_36);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorValueVector, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorValueVector, *const __policy_storage)>> = Self::assign_37);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorI32Vector, *const __policy_storage)>> = Self::assign_38);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorU8Vector, *const __policy_storage)>> = Self::assign_39);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorU16Vector, *const __policy_storage)>> = Self::assign_40);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorDriverActionSpec, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorDriverActionSpec, *const __policy_storage)>> = Self::assign_41);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorEdgeSpec, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorEdgeSpec, *const __policy_storage)>> = Self::assign_42);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSourceModuleSpec, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorSourceModuleSpec, *const __policy_storage)>> = Self::assign_43);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorStmtSpec, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorStmtSpec, *const __policy_storage)>> = Self::assign_44);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSyntheticModuleKind, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorSyntheticModuleKind, *const __policy_storage)>> = Self::assign_45);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorFuzzBinopOp, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorFuzzBinopOp, *const __policy_storage)>> = Self::assign_46);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorFieldType, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorFieldType, *const __policy_storage)>> = Self::assign_47);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorModuleVector, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorModuleVector, *const __policy_storage)>> = Self::assign_48);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorRecursionGroup, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorRecursionGroup, *const __policy_storage)>> = Self::assign_49);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorSubType, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorSubType, *const __policy_storage)>> = Self::assign_50);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*mut VectorValType, *const __policy_storage)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*mut VectorValType, *const __policy_storage)>> = Self::assign_51);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_38 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_38> = Self::assign_52);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_39 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_39> = Self::assign_53);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_40 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_40> = Self::assign_54);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_41 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_41> = Self::assign_55);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_42 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_42> = Self::assign_56);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_43 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_43> = Self::assign_57);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_44 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_44> = Self::assign_58);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_45 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_45> = Self::assign_59);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_46 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_46> = Self::assign_60);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_47 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_47> = Self::assign_61);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_48 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_48> = Self::assign_62);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_49 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_49> = Self::assign_63);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_50 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_50> = Self::assign_64);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_51 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_51> = Self::assign_65);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_52 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_52> = Self::assign_66);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_53 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_53> = Self::assign_67);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_54 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_54> = Self::assign_68);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_55 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_55> = Self::assign_69);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_56 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_56> = Self::assign_70);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_57 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_57> = Self::assign_71);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_58 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_58> = Self::assign_73);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_59 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_59> = Self::assign_74);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_60 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_60> = Self::assign_76);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_61 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_61> = Self::assign_77);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_62 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_62> = Self::assign_79);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_63 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_63> = Self::assign_80);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_64 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_64> = Self::assign_81);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_65 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_65> = Self::assign_82);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_66 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_66> = Self::assign_83);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_67 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_67> = Self::assign_84);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_68 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_68> = Self::assign_85);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_69 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_69> = Self::assign_86);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_70 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_70> = Self::assign_87);
#[cfg(feature = "unittests")]
rt::forward!(__policy_func_71 as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func_71> = Self::assign_88);
#[cfg(feature = "benchmarks")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const State)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*const __policy_storage, *const State)>> = Self::assign_91);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)> as Assign: assign(&self, p1: Ptr<rt::c_void>) -> Ptr<__policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)>> = Self::assign_92);

impl<T: Copy> CallWithArgsNode<Ptr<T>, bool> for __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool> {
    #[inline(always)]
    unsafe fn call(&self, __args: Ptr<T>) -> bool {
        __policy_func::<unsafe fn(*const __policy_storage, *const T) -> bool>::call_5(self, __args)
    }
}

impl<T: Copy, U: Copy> CallWithArgsNode<Ptr<T>, U> for __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U> {
    #[inline(always)]
    unsafe fn call(&self, __args: Ptr<T>) -> U {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T) -> U>::call_with_arg_2(self, __args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__policy_func_6 as CallWithArgsSmi<DirectHandle<String>, DirectHandle<Object, Handle<Object>>, ScopeIteratorScopeType, bool>: call(&self, __args: Ptr<DirectHandle<String>>, __args_2: Ptr<DirectHandle<Object, Handle<Object>>>, __args_3: ScopeIteratorScopeType) -> bool = Self::call_string);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u8) -> bool> as CallWithArgsNode<IsStaticFlag, bool>: call(&self, __args: IsStaticFlag) -> bool = Self::call_is_static_flag);

#[cfg(feature = "builtins")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> CallWithArgsSmi<T, TNode<U>, Ptr<V>, TNode<W>>
    for __policy_func<unsafe fn(*const __policy_storage, *mut T, *mut TNode<U>, *mut V) -> TNode<W>>
{
    #[inline(always)]
    unsafe fn call(&self, __args: Ptr<T>, __args_2: Ptr<TNode<U>>, __args_3: Ptr<V>) -> TNode<W> {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T, *mut TNode<U>, *mut V) -> TNode<W>>::call_t_node(
            self, __args, __args_2, __args_3,
        )
    }
}

impl<T: Copy> CallWithArgs<Ptr<T>> for __policy_func<unsafe fn(*const __policy_storage, *mut T)> {
    #[inline(always)]
    unsafe fn call(&self, __args: Ptr<T>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T)>::call(self, __args)
    }
}

impl<T: Copy> CallWithArgs<Ptr<T>> for __policy_func<unsafe fn(*const __policy_storage, *const T)> {
    #[inline(always)]
    unsafe fn call(&self, __args: Ptr<T>) {
        __policy_func::<unsafe fn(*const __policy_storage, *const T)>::call_6(self, __args)
    }
}

impl<T: Copy, U: Copy> CallWithArgsContext<Ptr<T>, U>
    for __policy_func<unsafe fn(*const __policy_storage, *const T, U)>
{
    #[inline(always)]
    unsafe fn call(&self, __args: Ptr<T>, __args_2: U) {
        __policy_func::<unsafe fn(*const __policy_storage, *const T, U)>::call_move_ptr(self, __args, __args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, i32)> as CallWithArgs<EmbedderStackState>: call(&self, __args: EmbedderStackState) = Self::call_embedder_stack_state);
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, f64)> as CallWithArgs<f64>: call(&self, __args: f64) = Self::call_with_arg);
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, i32)> as CallWithArgs<i32>: call(&self, __args: i32) = Self::call_with_arg);
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize)> as CallWithArgs<usize>: call(&self, __args: usize) = Self::call_with_arg);

impl<T: Copy, U: Copy> CallWithArgsOstream<Ptr<T>, U>
    for __policy_func<unsafe fn(*const __policy_storage, *mut T, U, U)>
{
    #[inline(always)]
    unsafe fn call(&self, __args: Ptr<T>, __args_2: U, __args_3: U) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T, U, U)>::call_move_move(
            self, __args, __args_2, __args_3,
        )
    }
}

impl<T: Copy, U: Copy> CallWithArgsContext<Ptr<T>, Ptr<U>>
    for __policy_func<unsafe fn(*const __policy_storage, *mut T, *const U)>
{
    #[inline(always)]
    unsafe fn call(&self, __args: Ptr<T>, __args_2: Ptr<U>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T, *const U)>::call_7(self, __args, __args_2)
    }
}

rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize, usize)> as CallWithArgsContext<usize, usize>: call(&self, __args: usize, __args_2: usize) = Self::call_usize_usize);

impl<T: Copy, U: Copy> CallWithArgsContext<Ptr<T>, Ptr<U>>
    for __policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U)>
{
    #[inline(always)]
    unsafe fn call(&self, __args: Ptr<T>, __args_2: Ptr<U>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T, *mut U)>::call_with_2_args(self, __args, __args_2)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle_2<Code>)> as CallWithArgsContext<Builtin, Ptr<Handle_2<Code>>>: call(&self, __args: Builtin, __args_2: Ptr<Handle_2<Code>>) = Self::call_builtin);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u8)> as CallWithArgs<ElementsKind>: call(&self, __args: ElementsKind) = Self::call_elements_kind);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u8, i32, i32)> as CallWithArgsOstream<ElementsKind, i32>: call(&self, __args: ElementsKind, __args_2: i32, __args_3: i32) = Self::call_elements_kind_i32);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u8, u8)> as CallWithArgsContext<ElementsKind, ElementsKind>: call(&self, __args: ElementsKind, __args_2: ElementsKind) = Self::call_elements_kind_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(__policy_func_106 as CallWithArgsNativeContext<Heap, usize, usize, bool>: call(&self, __args: Ptr<Heap>, __args_2: usize, __args_3: usize, __args_4: bool) = Self::call_heap);
#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)> as CallWithArgsContext<Ptr<Label>, LabelDistance>: call(&self, __args: Ptr<Label>, __args_2: LabelDistance) = Self::call_label);
#[cfg(feature = "builtins")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, u8, *mut TNode<IntPtrT>)> as CallWithArgsContext<MachineRepresentation, Ptr<TNode<IntPtrT>>>: call(&self, __args: MachineRepresentation, __args_2: Ptr<TNode<IntPtrT>>) = Self::call_machine_representation);

impl<T: Copy, U: Copy, V: Copy, W: Copy> CallWithArgsNativeContext<T, Ptr<U>, Ptr<V>, Ptr<W>>
    for __policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U, *mut V, *mut W)>
{
    #[inline(always)]
    unsafe fn call(&self, __args: Ptr<T>, __args_2: Ptr<U>, __args_3: Ptr<V>, __args_4: Ptr<W>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut T, *mut U, *mut V, *mut W)>::call_move_move_2(
            self, __args, __args_2, __args_3, __args_4,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(__policy_func<unsafe fn(*const __policy_storage, usize) -> *mut rt::c_void> as CallWithArgsNode<usize, Ptr<rt::c_void>>: call(&self, __args: usize) -> Ptr<rt::c_void> = Self::call_usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_3<T> {
    pub __f: __policy_func<unsafe fn(*const __policy_storage) -> T>,
}

rt::keeps!([T: Copy] function_3<T> = unsafe fn(*const __policy_storage) -> T, __f.__buf, __func, __policy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_2<T, U = bool> {
    pub __f: __policy_func<unsafe fn(*const __policy_storage, T) -> U>,
}

rt::keeps!([T: Copy, U: Copy] function_2<T, U> = unsafe fn(*const __policy_storage, T) -> U, __f.__buf, __func, __policy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_8<T, U = T, V = *mut bool, W = bool> {
    pub __f: __policy_func<unsafe fn(*const __policy_storage, T, U, V) -> W>,
}

rt::keeps!([T: Copy, U: Copy, V: Copy, W: Copy] function_8<T, U, V, W> = unsafe fn(*const __policy_storage, T, U, V) -> W, __f.__buf, __func, __policy);

#[cfg(feature = "v8")]
pub type function_12 = function_8<*mut DirectHandle<String>, *mut DirectHandle<Object, Handle<Object>>, u32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_4<T, U, V> {
    pub __f: __policy_func<unsafe fn(*const __policy_storage, T, U) -> V>,
}

rt::keeps!([T: Copy, U: Copy, V: Copy] function_4<T, U, V> = unsafe fn(*const __policy_storage, T, U) -> V, __f.__buf, __func, __policy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_11<T, U = isize, V = f32, W = f64, X = W> {
    pub __f: __policy_func<unsafe fn(*const __policy_storage, T, U, V, W) -> X>,
}

rt::keeps!([T: Copy, U: Copy, V: Copy, W: Copy, X: Copy] function_11<T, U, V, W, X> = unsafe fn(*const __policy_storage, T, U, V, W) -> X, __f.__buf, __func, __policy);

#[cfg(feature = "builtins")]
pub type function_13 = function_2<*mut TNode<NativeContext>, pair<TNode<JSFunction>, TNode<JSFunction>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_5<T, U, V> {
    pub __f: __policy_func<unsafe fn(T, U, V)>,
}

rt::keeps!([T: Copy, U: Copy, V: Copy] function_5<T, U, V> = unsafe fn(T, U, V), __f.__buf, __func, __policy);

#[cfg(feature = "benchmarks")]
pub type function_14 = function_2<i32, unique_ptr<ThreadRunnerBase, default_delete<ThreadRunnerBase>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function<T, U = *const __policy_storage> {
    pub __f: __policy_func<unsafe fn(T, U)>,
}

rt::keeps!([T: Copy, U: Copy] function<T, U> = unsafe fn(T, U), __f.__buf, __func, __policy);

#[cfg(feature = "v8")]
pub type function_15 =
    function_5<*mut result<OwnedRelativeTo, TemporalError>, *const __policy_storage, *mut string_view>;

#[cfg(feature = "v8")]
pub type function_16 =
    function_5<*mut result<OwnedRelativeTo, TemporalError>, *const __policy_storage, *mut u16string_view>;

#[cfg(feature = "unittests")]
pub type function_17 = function_4<*mut v8_isolate::Isolate, *mut Local<v8_object::Object>, Maybe<bool>>;

#[cfg(feature = "unittests")]
pub type function_18 = function_4<*mut v8_isolate::Isolate, *mut Local<SharedArrayBuffer>, Maybe<u32>>;

#[cfg(feature = "builtins")]
pub type function_19 = function_4<*mut TNode<Float64T>, *mut TNode<Float64T>, TNode<Float64T>>;

#[cfg(feature = "builtins")]
pub type function_20 = function_4<*mut TNode<Context>, *mut TNode<HeapObject>, TNode<HeapObject>>;

#[cfg(feature = "cctest")]
pub type function_21 = function_4<*mut CodeStubAssembler, *mut TNode<IntPtrT>, TNode<NameDictionary>>;

#[cfg(feature = "builtins")]
pub type function_22 =
    function_8<*mut TNode<Smi>, *mut TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, TNode<Object>>;

#[cfg(feature = "cctest")]
pub type function_23 = function_4<*mut CodeStubAssembler, *mut TNode<IntPtrT>, TNode<OrderedHashMap>>;

#[cfg(feature = "cctest")]
pub type function_24 = function_4<*mut CodeStubAssembler, *mut TNode<IntPtrT>, TNode<OrderedHashSet>>;

#[cfg(feature = "cctest")]
pub type function_25 = function_4<*mut CodeStubAssembler, *mut TNode<IntPtrT>, TNode<OrderedNameDictionary>>;

#[cfg(feature = "builtins")]
pub type function_26 = function_8<*mut ArrayBuiltinsAssembler, *mut TNode<Object>, *mut TNode<UintPtrT>, TNode<JSAny>>;

#[cfg(feature = "builtins")]
pub type function_27 = function_11<
    *mut TNode<Smi>,
    *mut TypedCodeAssemblerVariable<Smi>,
    *mut CodeAssemblerLabel,
    *mut TypedCodeAssemblerVariable<Float64T>,
    TNode<Number>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_6 {
    pub __f: __policy_func<unsafe fn(*const __policy_storage)>,
}

rt::keeps!(function_6 = unsafe fn(*const __policy_storage), __f.__buf, __func, __policy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_7<T, U, V = U> {
    pub __f: __policy_func<unsafe fn(*const __policy_storage, T, U, V)>,
}

rt::keeps!([T: Copy, U: Copy, V: Copy] function_7<T, U, V> = unsafe fn(*const __policy_storage, T, U, V), __f.__buf, __func, __policy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_9<T, U, V, W> {
    pub __f: __policy_func<unsafe fn(*const __policy_storage, T, U, V, W)>,
}

rt::keeps!([T: Copy, U: Copy, V: Copy, W: Copy] function_9<T, U, V, W> = unsafe fn(*const __policy_storage, T, U, V, W), __f.__buf, __func, __policy);

pub type function_28 = function_9<i32, *mut span<u8>, *mut span<u8>, *mut string_view>;

#[cfg(feature = "unittests")]
pub type function_29 =
    function_5<*const __policy_storage, *mut unique_ptr<IdleTask, default_delete<IdleTask>>, *const SourceLocation>;

#[cfg(feature = "unittests")]
pub type function_30 =
    function_5<*const __policy_storage, *mut unique_ptr<Task, default_delete<Task>>, *const SourceLocation>;

#[cfg(feature = "unittests")]
pub type function_31 = function_7<*mut unique_ptr<Task, default_delete<Task>>, f64, *const SourceLocation>;

#[cfg(feature = "cctest")]
pub type function_32 = function_5<*const __policy_storage, *mut Local<v8_context::Context>, *mut Local<Message>>;

#[cfg(feature = "builtins")]
pub type function_33 = function_7<*mut TNode<EphemeronHashTable>, *mut TNode<IntPtrT>, *mut TNode<JSAny>>;

#[cfg(feature = "builtins")]
pub type function_34 = function_5<*const __policy_storage, *mut TNode<HeapObject>, *mut TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type function_35 = function_5<*const __policy_storage, *mut TNode<Name>, *mut function_3<TNode<Object>>>;

#[cfg(feature = "builtins")]
pub type function_36 = function_5<*const __policy_storage, *mut TNode<NameDictionary>, *mut TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type function_37 =
    function_9<*mut TNode<NativeContext>, *mut TNode<JSPromise>, *mut TNode<JSReceiver>, *mut CodeAssemblerLabel>;

#[cfg(feature = "builtins")]
pub type function_38 = function_5<*const __policy_storage, *mut TNode<OrderedHashMap>, *mut TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type function_39 = function_5<*const __policy_storage, *mut TNode<OrderedHashSet>, *mut TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_10<T> {
    pub __f: __policy_func<
        unsafe fn(
            *const __policy_storage,
            *mut TNode<JSAnyNotSmi>,
            *mut TNode<JSAnyNotSmi>,
            *mut TNode<Map>,
            *mut TNode<Int32T>,
            *mut TNode<T>,
            *mut CodeAssemblerLabel,
            *mut CodeAssemblerLabel,
        ),
    >,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "builtins")]
rt::keeps!([T: Copy] function_10<T> = unsafe fn(*const __policy_storage, *mut TNode<JSAnyNotSmi>, *mut TNode<JSAnyNotSmi>, *mut TNode<Map>, *mut TNode<Int32T>, *mut TNode<T>, *mut CodeAssemblerLabel, *mut CodeAssemblerLabel), __f.__buf, __func, __policy);

#[cfg(feature = "v8")]
pub type function_40 = function_5<*const __policy_storage, *mut TNode<Number>, *mut TNode<Object>>;

#[cfg(feature = "v8")]
pub type function_41 = function_7<u8, *mut Handle_2<String>, *mut Handle<Object>>;

impl<T: Copy> function_3<T> {
    #[cfg(not(feature = "libv8.so"))]
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new() -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage) -> T>: New_3,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage) -> T> as New_3>::new() }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage) -> T>: NewCopy_2,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage) -> T> as NewCopy_2>::new_copy(other.__f.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage) -> T>: NewMove_3,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage) -> T> as NewMove_3>::new_move(other.__f.p()) }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct<_Fp: Copy>(&self, mut __f: _Fp)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> T>: ConstructProcessCrashClosure<_Fp>,
    {
        <__policy_func<unsafe fn(*const __policy_storage) -> T> as ConstructProcessCrashClosure<_Fp>>::construct(
            &self.__f,
            __f.p(),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn construct_2<_Fp: Copy, U: Copy>(&self, __f: U)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> T>: ConstructFn_3<U, _Fp>,
    {
        <__policy_func<unsafe fn(*const __policy_storage) -> T> as ConstructFn_3<U, _Fp>>::construct(&self.__f, __f);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign(&self, __f: Ptr<Self>) -> Ptr<Self>
    where
        Self: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage) -> T>: NewCopy_2,
    {
        Ptr::to(&mut rt::scoped(Self::new_copy(__f)).0).swap(self.p());
        self.p()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_move_<_Fp: Copy>(&self, __f: Ptr<_Fp>) -> Ptr<Self>
    where
        Self: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage) -> T>: ConstructProcessCrashClosure<_Fp>,
    {
        {
            rt::object!(Self, t = Self::construct::<_Fp>(*__f));
            t.swap(self.p());
        }
        self.p()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> T>: Destroy_3,
    {
        <__policy_func<unsafe fn(*const __policy_storage) -> T> as Destroy_3>::destroy(&self.__f);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// function modifiers:
    #[inline]
    pub unsafe fn swap(&self, __f: Ptr<Self>) { self.__f.swap(__f.__f.p()); }

    #[cfg(not(feature = "libv8.so"))]
    /// function capacity:
    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.__f.to_bool() }

    #[cfg(not(feature = "libv8.so"))]
    /// function invocation:
    #[inline]
    pub unsafe fn call(&self) -> T { self.__f.call_3() }
}

impl<T: Copy, U: Copy> function_2<T, U> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new() -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, T) -> U>: New_2,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage, T) -> U> as New_2>::new() }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, T) -> U>: NewCopy_3,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage, T) -> U> as NewCopy_3>::new_copy(other.__f.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, T) -> U>: NewMove_2,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage, T) -> U> as NewMove_2>::new_move(other.__f.p()) }
    }

    #[inline]
    pub unsafe fn construct_2<_Fp: Copy>(&self, mut __f: _Fp)
    where
        __policy_func<unsafe fn(*const __policy_storage, T) -> U>: ConstructPickRelatedClosure<_Fp>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T) -> U> as ConstructPickRelatedClosure<_Fp>>::construct(
            &self.__f,
            __f.p(),
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_move_<_Fp: Copy>(&self, __f: Ptr<_Fp>) -> Ptr<Self>
    where
        Self: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, T) -> U>: ConstructPickRelatedClosure<_Fp>,
    {
        {
            rt::object!(Self, t = Self::construct_2::<_Fp>(*__f));
            t.swap(self.p());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage, T) -> U>: Destroy_2,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T) -> U> as Destroy_2>::destroy(&self.__f);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn swap(&self, __f: Ptr<Self>) { self.__f.swap(__f.__f.p()); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.__f.to_bool() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn call_2<V: Copy, W: Copy>(&self, __args: V) -> W
    where
        __policy_func<unsafe fn(*const __policy_storage, T) -> U>: CallWithArgsNode<V, W>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T) -> U> as CallWithArgsNode<V, W>>::call(&self.__f, __args)
    }

    #[inline]
    pub unsafe fn call_3(&self, __args: T) -> U { self.__f.call_with_arg_4(__args) }
}

impl<T: Copy, U: Copy> function<T, U> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        __policy_func<unsafe fn(T, U)>: New,
    {
        Self { __f: <__policy_func<unsafe fn(T, U)> as New>::new() }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        __policy_func<unsafe fn(T, U)>: NewCopy,
    {
        Self { __f: <__policy_func<unsafe fn(T, U)> as NewCopy>::new_copy(other.__f.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        __policy_func<unsafe fn(T, U)>: NewMove,
    {
        Self { __f: <__policy_func<unsafe fn(T, U)> as NewMove>::new_move(other.__f.p()) }
    }

    #[inline]
    pub unsafe fn construct<_Fp: Copy>(&self, mut __f: _Fp)
    where
        __policy_func<unsafe fn(T, U)>: Construct<_Fp>,
    {
        <__policy_func<unsafe fn(T, U)> as Construct<_Fp>>::construct(&self.__f, __f.p());
    }

    #[inline]
    pub unsafe fn construct_2<_Fp: Copy, V: Copy>(&self, __f: V)
    where
        __policy_func<unsafe fn(T, U)>: ConstructGenerateArrayLengthClosure<V, _Fp>,
    {
        <__policy_func<unsafe fn(T, U)> as ConstructGenerateArrayLengthClosure<V, _Fp>>::construct(&self.__f, __f);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign(&self, __f: Ptr<Self>) -> Ptr<Self>
    where
        Self: rt::Destroy,
        __policy_func<unsafe fn(T, U)>: NewCopy,
    {
        Ptr::to(&mut rt::scoped(Self::new_copy(__f)).0).swap(self.p());
        self.p()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_move_<_Fp: Copy>(&self, __f: Ptr<_Fp>) -> Ptr<Self>
    where
        Self: rt::Destroy,
        __policy_func<unsafe fn(T, U)>: Construct<_Fp>,
    {
        {
            rt::object!(Self, t = Self::construct::<_Fp>(*__f));
            t.swap(self.p());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(T, U)>: Destroy,
    {
        <__policy_func<unsafe fn(T, U)> as Destroy>::destroy(&self.__f);
    }

    #[inline]
    pub unsafe fn swap(&self, __f: Ptr<Self>) { self.__f.swap(__f.__f.p()); }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.__f.to_bool() }
}

impl<T: Copy, U: Copy, V: Copy> function_4<T, U, V> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new() -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U) -> V>: New_5,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage, T, U) -> V> as New_5>::new() }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U) -> V>: NewCopy_4,
    {
        Self {
            __f: <__policy_func<unsafe fn(*const __policy_storage, T, U) -> V> as NewCopy_4>::new_copy(other.__f.p()),
        }
    }

    #[inline]
    pub unsafe fn construct<_Fp: Copy>(&self, mut __f: _Fp)
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U) -> V>: ConstructAddClosure<_Fp>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T, U) -> V> as ConstructAddClosure<_Fp>>::construct(
            &self.__f,
            __f.p(),
        );
    }

    #[inline]
    pub unsafe fn construct_2<_Fp: Copy>(&self, __f: _Fp)
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U) -> V>: ConstructFn<_Fp>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T, U) -> V> as ConstructFn<_Fp>>::construct(&self.__f, __f);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign(&self, __f: Ptr<Self>) -> Ptr<Self>
    where
        Self: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, T, U) -> V>: NewCopy_4,
    {
        Ptr::to(&mut rt::scoped(Self::new_copy(__f)).0).swap(self.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U) -> V>: Destroy_5,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T, U) -> V> as Destroy_5>::destroy(&self.__f);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn swap(&self, __f: Ptr<Self>) { self.__f.swap(__f.__f.p()); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.__f.to_bool() }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> function_9<T, *mut U, *mut V, *mut W> {
    #[inline]
    pub unsafe fn new() -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, T, *mut U, *mut V, *mut W)>: New_6,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage, T, *mut U, *mut V, *mut W)> as New_6>::new() }
    }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.__f.to_bool() }
}

impl<T: Copy, U: Copy> function_5<*const __policy_storage, T, U> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new() -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U)>: New_4,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage, T, U)> as New_4>::new() }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U)>: NewCopy_5,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage, T, U)> as NewCopy_5>::new_copy(other.__f.p()) }
    }

    #[inline]
    pub unsafe fn call<V: Copy, W: Copy>(&self, __args: V, __args_2: W)
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U)>: CallWithArgsContext<V, W>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T, U)> as CallWithArgsContext<V, W>>::call(
            &self.__f, __args, __args_2,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy> function_5<T, U, V> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn from_ptrrtcvoid(p1: Ptr<rt::c_void>) -> Self
    where
        __policy_func<unsafe fn(T, U, V)>: New_4,
    {
        Self { __f: <__policy_func<unsafe fn(T, U, V)> as New_4>::new() }
    }

    #[inline]
    pub unsafe fn construct<_Fp: Copy>(&self, mut __f: _Fp)
    where
        __policy_func<unsafe fn(T, U, V)>: ConstructGetKeywordValuesFromLocaleClosure<_Fp>,
    {
        <__policy_func<unsafe fn(T, U, V)> as ConstructGetKeywordValuesFromLocaleClosure<_Fp>>::construct(
            &self.__f,
            __f.p(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(T, U, V)>: Destroy_4,
    {
        <__policy_func<unsafe fn(T, U, V)> as Destroy_4>::destroy(&self.__f);
    }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.__f.to_bool() }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> function<*const __policy_storage, *mut TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn from_ptrrtcvoid(p1: Ptr<rt::c_void>) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut TNode<T>)>: New,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage, *mut TNode<T>)> as New>::new() }
    }
}

impl<T: Copy, U: Copy, V: Copy> function_7<*mut T, U, V> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut T, U, V)>: NewCopy_6,
    {
        Self {
            __f: <__policy_func<unsafe fn(*const __policy_storage, *mut T, U, V)> as NewCopy_6>::new_copy(
                other.__f.p(),
            ),
        }
    }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.__f.to_bool() }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> function_9<*mut T, *mut U, *mut V, *mut W> {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U, *mut V, *mut W)>: NewCopy_7,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U, *mut V, *mut W)> as NewCopy_7>::new_copy(other.__f.p()) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> function_4<*mut v8_isolate::Isolate, T, U> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate, T) -> U>: NewMove_4,
    {
        Self { __f: <__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate, T) -> U> as NewMove_4>::new_move(other.__f.p()) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_3<_Fp: Copy>(&self, mut __f: _Fp)
    where
        _Fp: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate, T) -> U>:
            ConstructTestBodyClosureStdFunctionAdaptor<_Fp>,
    {
        let _f = rt::guard(__f.p());
        <__policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate, T) -> U> as ConstructTestBodyClosureStdFunctionAdaptor<_Fp>>::construct(&self.__f, __f.p());
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move<_Fp: Copy, V: Copy>(&self, __f: V) -> Ptr<Self>
    where
        _Fp: rt::Destroy + NewMoveActionAdaptor<V>,
        Self: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate, T) -> U>:
            ConstructTestBodyClosureStdFunctionAdaptor<_Fp>,
    {
        {
            rt::object!(Self, t = Self::construct_3::<_Fp>(<_Fp as NewMoveActionAdaptor<V>>::new_move(__f)));
            t.swap(self.p());
        }
        self.p()
    }
}

impl<T: Copy, U: Copy> function_5<*const __policy_storage, *mut T, *mut U> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U)>: NewMove_5,
    {
        Self {
            __f: <__policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U)> as NewMove_5>::new_move(
                other.__f.p(),
            ),
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign(&self, __f: Ptr<Self>) -> Ptr<Self>
    where
        Self: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U)>: NewCopy_5,
    {
        Ptr::to(&mut rt::scoped(Self::new_copy(__f)).0).swap(self.p());
        self.p()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn swap(&self, __f: Ptr<Self>) { self.__f.swap(__f.__f.p()); }

    #[inline]
    pub unsafe fn call_2(&self, mut __args: T, mut __args_2: U) { self.__f.call_with_2_args(__args.p(), __args_2.p()); }
}

impl<T: Copy> function_2<T> {
    #[inline]
    pub unsafe fn construct(&self, __f: Option<unsafe fn(T) -> bool>)
    where
        __policy_func<unsafe fn(*const __policy_storage, T) -> bool>: ConstructFn_2<T, Option<unsafe fn(T) -> bool>>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T) -> bool> as ConstructFn_2<
            T,
            Option<unsafe fn(T) -> bool>,
        >>::construct(&self.__f, __f);
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> function_8<T, U, V, W> {
    #[inline]
    pub unsafe fn construct<_Fp: Copy>(&self, mut __f: _Fp)
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U, V) -> W>: ConstructAnalyzeClosure<_Fp>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T, U, V) -> W> as ConstructAnalyzeClosure<_Fp>>::construct(
            &self.__f,
            __f.p(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U, V) -> W>: Destroy_7,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T, U, V) -> W> as Destroy_7>::destroy(&self.__f);
    }
}

impl<T: Copy, U: Copy> function_2<*mut T, U> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_3<_Fp: Copy>(&self, mut __f: _Fp)
    where
        _Fp: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>:
            ConstructTestBodyClosureStdFunctionAdaptor_2<_Fp>,
    {
        let _f = rt::guard(__f.p());
        <__policy_func<unsafe fn(*const __policy_storage, *mut T) -> U> as ConstructTestBodyClosureStdFunctionAdaptor_2<_Fp>>::construct(&self.__f, __f.p());
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move_action_adaptor(&self, __f: Ptr<ActionAdaptor<Self>>) -> Ptr<Self>
    where
        Self: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>:
            ConstructTestBodyClosureStdFunctionAdaptor_2<ActionAdaptor<Self>>,
    {
        {
            rt::object!(
                Self,
                t = Self::construct_3::<ActionAdaptor<function_2<*mut T, U>>>(ActionAdaptor::new_move(__f))
            );
            t.swap(self.p());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn call(&self, mut __args: T) -> U { self.__f.call_with_arg_2(__args.p()) }
}

#[cfg(not(feature = "libv8.so"))]
impl function_3<usize> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_3<_Fp: Copy>(&self, mut __f: _Fp)
    where
        _Fp: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage) -> usize>: ConstructUsize<_Fp>,
    {
        let _f = rt::guard(__f.p());
        <__policy_func<unsafe fn(*const __policy_storage) -> usize> as ConstructUsize<_Fp>>::construct(
            &self.__f,
            __f.p(),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move__2<_Fp: Copy, T: Copy>(&self, __f: T) -> Ptr<Self>
    where
        _Fp: rt::Destroy + NewMoveActionAdaptor<T>,
        __policy_func<unsafe fn(*const __policy_storage) -> usize>: ConstructUsize<_Fp>,
    {
        {
            rt::object!(Self, t = Self::construct_3::<_Fp>(<_Fp as NewMoveActionAdaptor<T>>::new_move(__f)));
            t.swap(self.p());
        }
        self.p()
    }
}

#[cfg(feature = "builtins")]
impl function_27 {
    #[inline]
    pub unsafe fn construct<const N: u8>(&self, mut __f: UnaryOpAssemblerImplIncrementOrDecrementClosure<N>)
    where
        __policy_func_96: ConstructIncrementOrDecrementClosure<N, UnaryOpAssemblerImplIncrementOrDecrementClosure<N>>,
    {
        <__policy_func_96 as ConstructIncrementOrDecrementClosure<
            N,
            UnaryOpAssemblerImplIncrementOrDecrementClosure<N>,
        >>::construct(&self.__f, __f.p());
    }
}

impl function_6 {
    #[inline]
    pub unsafe fn construct<_Fp: Copy>(&self, mut __f: _Fp)
    where
        __policy_func<unsafe fn(*const __policy_storage)>: ConstructFuzzOneClosure<_Fp>,
    {
        <__policy_func<unsafe fn(*const __policy_storage)> as ConstructFuzzOneClosure<_Fp>>::construct(
            &self.__f,
            __f.p(),
        );
    }

    #[inline]
    pub unsafe fn construct_from_test_body_closure<_Fp: Copy>(&self, __f: Ptr<_Fp>)
    where
        __policy_func<unsafe fn(*const __policy_storage)>: ConstructTestBodyClosure_3<_Fp>,
    {
        <__policy_func<unsafe fn(*const __policy_storage)> as ConstructTestBodyClosure_3<_Fp>>::construct(
            &self.__f, __f,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_2<_Fp: Copy>(&self, mut __f: _Fp)
    where
        _Fp: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage)>: ConstructTestBodyClosureStdFunctionAdaptor_3<_Fp>,
    {
        let _f = rt::guard(__f.p());
        <__policy_func<unsafe fn(*const __policy_storage)> as ConstructTestBodyClosureStdFunctionAdaptor_3<_Fp>>::construct(&self.__f, __f.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.__f.destroy_218(); }

    #[inline]
    pub unsafe fn call(&self) { self.__f.call_fn_4(); }
}

#[cfg(not(feature = "libv8.so"))]
impl function_7<*mut ostream, usize> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_2<_Fp: Copy>(&self, __f: Ptr<_Fp>)
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)>:
            ConstructGenerateMacroFunctionDeclarationClosure<_Fp>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)> as ConstructGenerateMacroFunctionDeclarationClosure<_Fp>>::construct(&self.__f, __f);
    }
}

impl<T: Copy, U: Copy, V: Copy> function_7<T, U, V> {
    #[inline]
    pub unsafe fn construct<_Fp: Copy>(&self, mut __f: _Fp)
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U, V)>: ConstructTestBodyClosure<_Fp>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T, U, V)> as ConstructTestBodyClosure<_Fp>>::construct(
            &self.__f,
            __f.p(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U, V)>: Destroy_6,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T, U, V)> as Destroy_6>::destroy(&self.__f);
    }
}

#[cfg(feature = "builtins")]
impl function_37 {
    #[inline]
    pub unsafe fn construct<_Fp: Copy>(&self, mut __f: _Fp)
    where
        __policy_func_111: ConstructGenerateAsyncFromSyncIteratorPrototypeReturnImplClosure<_Fp>,
    {
        <__policy_func_111 as ConstructGenerateAsyncFromSyncIteratorPrototypeReturnImplClosure<_Fp>>::construct(
            &self.__f,
            __f.p(),
        );
    }
}

#[cfg(feature = "builtins")]
impl<T: Copy> function_10<T> {
    #[inline]
    pub unsafe fn construct<_Fp: Copy>(&self, mut __f: _Fp)
    where
        __policy_func<
            unsafe fn(
                *const __policy_storage,
                *mut TNode<JSAnyNotSmi>,
                *mut TNode<JSAnyNotSmi>,
                *mut TNode<Map>,
                *mut TNode<Int32T>,
                *mut TNode<T>,
                *mut CodeAssemblerLabel,
                *mut CodeAssemblerLabel,
            ),
        >: ConstructGenerateGetPropertyImplClosure<_Fp>,
    {
        <__policy_func<
            unsafe fn(
                *const __policy_storage,
                *mut TNode<JSAnyNotSmi>,
                *mut TNode<JSAnyNotSmi>,
                *mut TNode<Map>,
                *mut TNode<Int32T>,
                *mut TNode<T>,
                *mut CodeAssemblerLabel,
                *mut CodeAssemblerLabel,
            ),
        > as ConstructGenerateGetPropertyImplClosure<_Fp>>::construct(&self.__f, __f.p());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<
            unsafe fn(
                *const __policy_storage,
                *mut TNode<JSAnyNotSmi>,
                *mut TNode<JSAnyNotSmi>,
                *mut TNode<Map>,
                *mut TNode<Int32T>,
                *mut TNode<T>,
                *mut CodeAssemblerLabel,
                *mut CodeAssemblerLabel,
            ),
        >: Destroy_10,
    {
        <__policy_func<
            unsafe fn(
                *const __policy_storage,
                *mut TNode<JSAnyNotSmi>,
                *mut TNode<JSAnyNotSmi>,
                *mut TNode<Map>,
                *mut TNode<Int32T>,
                *mut TNode<T>,
                *mut CodeAssemblerLabel,
                *mut CodeAssemblerLabel,
            ),
        > as Destroy_10>::destroy(&self.__f);
    }

    #[inline]
    pub unsafe fn call(
        &self,
        mut __args: TNode<JSAnyNotSmi>,
        mut __args_2: TNode<JSAnyNotSmi>,
        mut __args_3: TNode<Map>,
        mut __args_4: TNode<Int32T>,
        mut __args_5: TNode<T>,
        __args_6: Ptr<CodeAssemblerLabel>,
        __args_7: Ptr<CodeAssemblerLabel>,
    ) {
        self.__f.call_js_any_not_smi(
            __args.p(),
            __args_2.p(),
            __args_3.p(),
            __args_4.p(),
            __args_5.p(),
            __args_6,
            __args_7,
        );
    }
}

#[cfg(feature = "unittests")]
impl function<*const __policy_storage, *mut NewIsolateScope> {
    #[inline]
    pub unsafe fn construct_from_test_body_closure<_Fp: Copy>(&self, mut __f: _Fp)
    where
        _Fp: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)>: ConstructTestBodyClosure_2<_Fp>,
    {
        let _f = rt::guard(__f.p());
        <__policy_func<unsafe fn(*const __policy_storage, *mut NewIsolateScope)> as ConstructTestBodyClosure_2<_Fp>>::construct(&self.__f, __f.p());
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> function_2<*mut v8_isolate::Isolate, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign(&self, __f: Ptr<Self>) -> Ptr<Self>
    where
        Self: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate) -> T>: NewCopy_3,
    {
        Ptr::to(&mut rt::scoped(Self::new_copy(__f)).0).swap(self.p());
        self.p()
    }
}

impl<T: Copy> function<*const __policy_storage, *const T> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_move(&self, __f: Ptr<Self>) -> Ptr<Self>
    where
        __policy_func<unsafe fn(*const __policy_storage, *const T)>: Assign,
    {
        self.p()
            .cast::<__maybe_derive_from_unary_function>()
            .assign_move(__maybe_derive_from_unary_function { _empty: 0 });
        self.__f.assign_move(__f.__f.p());
        self.p()
    }
}

impl<T: Copy, U: Copy> function<T, *const U> {
    #[inline]
    pub unsafe fn assign_ptrrtcvoid(&self, p1: Ptr<rt::c_void>) -> Ptr<Self>
    where
        __policy_func<unsafe fn(T, *const U)>: Assign,
    {
        <__policy_func<unsafe fn(T, *const U)> as Assign>::assign(&self.__f, Ptr::null());
        self.p()
    }
}

#[cfg(not(feature = "libv8.so"))]
impl function_2<*const string> {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn assign_move__2<_Fp: Copy>(&self, __f: Ptr<_Fp>) -> Ptr<Self>
    where
        _Fp: rt::Destroy + NewMoveReduceClosure,
        Self: ConstructRunClosure<_Fp>,
    {
        {
            rt::scoped!(_Fp, t = <_Fp as NewMoveReduceClosure>::new_move(__f));
            rt::object!(Self, t_2 = <Self as ConstructRunClosure<_Fp>>::construct(t.p()));
            t_2.swap(self.p());
        }
        self.p()
    }
}

#[cfg(feature = "unittests")]
impl function_17 {
    #[inline]
    pub unsafe fn assign_move_2<_Fp: Copy>(&self, __f: Ptr<_Fp>) -> Ptr<Self>
    where
        __policy_func_74: ConstructAddClosure<_Fp>,
    {
        {
            rt::object!(Self, t = Self::construct::<_Fp>(*__f));
            t.swap(self.p());
        }
        self.p()
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> function_11<T, U, V, W, X> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U, V, W) -> X>: Destroy_9,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T, U, V, W) -> X> as Destroy_9>::destroy(&self.__f);
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> function_9<T, U, V, W> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U, V, W)>: Destroy_8,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T, U, V, W)> as Destroy_8>::destroy(&self.__f);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> function_8<*mut ostream, *const Graph, *mut T> {
    #[inline]
    pub unsafe fn call(&self, __args: Ptr<ostream>, __args_2: Ptr<Graph>, mut __args_3: T) -> bool {
        self.__f.call_graph(__args, __args_2, __args_3.p())
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> function_8<*mut T, *mut U, V, W> {
    #[inline]
    pub unsafe fn call<X: Copy>(&self, mut __args: T, mut __args_2: U, __args_3: X) -> W
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U, V) -> W>: CallWithArgsSmi<T, U, X, W>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U, V) -> W> as CallWithArgsSmi<T, U, X, W>>::call(
            &self.__f,
            __args.p(),
            __args_2.p(),
            __args_3,
        )
    }
}

impl<T: Copy> function_4<T, T, T> {
    #[inline]
    pub unsafe fn call_2(&self, __args: T, __args_2: T) -> T { self.__f.call_with_2_args_2(__args, __args_2) }
}

impl<T: Copy> function_8<T, T, *mut bool, T> {
    #[inline]
    pub unsafe fn call_bool(&self, __args: T, __args_2: T, __args_3: Ptr<bool>) -> T {
        self.__f.call_move_move_bool(__args, __args_2, __args_3)
    }
}

impl<T: Copy> function<*mut T> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<T>) { self.__f.call_2(ret); }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    function_5<*mut result<T, TemporalError>, *const __policy_storage, *mut basic_string_view<U, V>>
{
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<result<T, TemporalError>>, mut __args: basic_string_view<U, V>) {
        self.__f.call_with_arg_3(ret, __args.p());
    }
}

impl<T: Copy, U: Copy, V: Copy> function_4<*mut T, *mut U, V> {
    #[inline]
    pub unsafe fn call_3(&self, __args: Ptr<T>, mut __args_2: U) -> V { self.__f.call_move(__args, __args_2.p()) }
}

impl<T: Copy, U: Copy, V: Copy> function_4<*mut T, U, V> {
    #[inline]
    pub unsafe fn call_isolate(&self, __args: Ptr<T>, __args_2: U) -> V { self.__f.call_move_isolate(__args, __args_2) }
}

#[cfg(feature = "v8")]
impl<T: Copy> function_4<*mut Isolate, *const FormattedValue, MaybeDirectHandle<T>> {
    #[inline]
    pub unsafe fn call(&self, __args: Ptr<Isolate>, __args_2: Ptr<FormattedValue>) -> MaybeDirectHandle<T> {
        self.__f.call_formatted_value(__args, __args_2)
    }
}

impl<T: Copy, U: Copy> function_4<*mut T, *mut U, U> {
    #[inline]
    pub unsafe fn call(&self, mut __args: T, mut __args_2: U) -> U { self.__f.call_move(__args.p(), __args_2.p()) }
}

impl<T: Copy> function_3<*mut T> {
    #[inline]
    pub unsafe fn call_2(&self) -> Ptr<T> { self.__f.call_4() }
}

impl<T: Copy> function<*const __policy_storage, T> {
    #[inline]
    pub unsafe fn call<U: Copy>(&self, __args: U)
    where
        __policy_func<unsafe fn(*const __policy_storage, T)>: CallWithArgs<U>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T)> as CallWithArgs<U>>::call(&self.__f, __args);
    }
}

impl<T: Copy> function<*const __policy_storage, *mut T> {
    #[inline]
    pub unsafe fn call_2(&self, mut __args: T) { self.__f.call(__args.p()); }
}

impl<T: Copy, U: Copy> function_7<T, U> {
    #[inline]
    pub unsafe fn call<V: Copy>(&self, __args: V, __args_2: U, __args_3: U)
    where
        __policy_func<unsafe fn(*const __policy_storage, T, U, U)>: CallWithArgsOstream<V, U>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T, U, U)> as CallWithArgsOstream<V, U>>::call(
            &self.__f, __args, __args_2, __args_3,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> function_5<*const __policy_storage, *mut unique_ptr<T, default_delete<T>>, *const SourceLocation> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_unique_ptr(&self, mut __args: unique_ptr<T, default_delete<T>>, __args_2: Ptr<SourceLocation>)
    where
        unique_ptr<T, default_delete<T>>: rt::Destroy,
    {
        let _args = rt::guard(__args.p());
        self.__f.call_7(__args.p(), __args_2);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> function_5<*const __policy_storage, T, *mut U> {
    #[inline]
    pub unsafe fn call_3<V: Copy>(&self, __args: V, mut __args_2: U)
    where
        __policy_func<unsafe fn(*const __policy_storage, T, *mut U)>: CallWithArgsContext<V, Ptr<U>>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, T, *mut U)> as CallWithArgsContext<V, Ptr<U>>>::call(
            &self.__f,
            __args,
            __args_2.p(),
        );
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> function_9<*mut T, U, V, W> {
    #[inline]
    pub unsafe fn call<X: Copy, Y: Copy, Z: Copy>(&self, __args: Ptr<T>, __args_2: X, __args_3: Y, __args_4: Z)
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut T, U, V, W)>: CallWithArgsNativeContext<T, X, Y, Z>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, *mut T, U, V, W)> as CallWithArgsNativeContext<T, X, Y, Z>>::call(&self.__f, __args, __args_2, __args_3, __args_4);
    }
}

impl<T: Copy, U: Copy, V: Copy> function_7<*mut T, *mut U, *mut V> {
    #[inline]
    pub unsafe fn call_2(&self, mut __args: T, mut __args_2: U, mut __args_3: V) {
        self.__f.call_with_3_args(__args.p(), __args_2.p(), __args_3.p());
    }
}

impl<T: Copy, U: Copy> function_5<*const __policy_storage, *mut T, U> {
    #[inline]
    pub unsafe fn call_4<V: Copy>(&self, mut __args: T, __args_2: Ptr<V>)
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut T, U)>: CallWithArgsContext<Ptr<T>, Ptr<V>>,
    {
        <__policy_func<unsafe fn(*const __policy_storage, *mut T, U)> as CallWithArgsContext<Ptr<T>, Ptr<V>>>::call(
            &self.__f,
            __args.p(),
            __args_2,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> rt::Destroy for function_3<T>
where
    __policy_func<unsafe fn(*const __policy_storage) -> T>: Destroy_3,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_3<T>) { function_3::<T>::destroy(&*this) }
}

impl<T: Copy, U: Copy> rt::Destroy for function_2<T, U>
where
    __policy_func<unsafe fn(*const __policy_storage, T) -> U>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_2<T, U>) { function_2::<T, U>::destroy(&*this) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> rt::Destroy for function_8<T, U, V, W>
where
    __policy_func<unsafe fn(*const __policy_storage, T, U, V) -> W>: Destroy_7,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_8<T, U, V, W>) { function_8::<T, U, V, W>::destroy(&*this) }
}

impl<T: Copy, U: Copy, V: Copy> rt::Destroy for function_4<T, U, V>
where
    __policy_func<unsafe fn(*const __policy_storage, T, U) -> V>: Destroy_5,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_4<T, U, V>) { function_4::<T, U, V>::destroy(&*this) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> rt::Destroy for function_11<T, U, V, W, X>
where
    __policy_func<unsafe fn(*const __policy_storage, T, U, V, W) -> X>: Destroy_9,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_11<T, U, V, W, X>) { function_11::<T, U, V, W, X>::destroy(&*this) }
}

impl<T: Copy, U: Copy, V: Copy> rt::Destroy for function_5<T, U, V>
where
    __policy_func<unsafe fn(T, U, V)>: Destroy_4,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_5<T, U, V>) { function_5::<T, U, V>::destroy(&*this) }
}

impl rt::Destroy for function_6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut function_6) { function_6::destroy(&*this) }
}

impl<T: Copy, U: Copy, V: Copy> rt::Destroy for function_7<T, U, V>
where
    __policy_func<unsafe fn(*const __policy_storage, T, U, V)>: Destroy_6,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_7<T, U, V>) { function_7::<T, U, V>::destroy(&*this) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> rt::Destroy for function_9<T, U, V, W>
where
    __policy_func<unsafe fn(*const __policy_storage, T, U, V, W)>: Destroy_8,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_9<T, U, V, W>) { function_9::<T, U, V, W>::destroy(&*this) }
}

#[cfg(feature = "builtins")]
impl<T: Copy> rt::Destroy for function_10<T>
where
    __policy_func<
        unsafe fn(
            *const __policy_storage,
            *mut TNode<JSAnyNotSmi>,
            *mut TNode<JSAnyNotSmi>,
            *mut TNode<Map>,
            *mut TNode<Int32T>,
            *mut TNode<T>,
            *mut CodeAssemblerLabel,
            *mut CodeAssemblerLabel,
        ),
    >: Destroy_10,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut function_10<T>) { function_10::<T>::destroy(&*this) }
}

pub trait New_3: Sized {
    unsafe fn new() -> Self;
}

pub trait New_2: Sized {
    unsafe fn new() -> Self;
}

#[cfg(not(feature = "libv8.so"))]
pub trait New_4: Sized {
    unsafe fn new() -> Self;
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

pub trait New_5: Sized {
    unsafe fn new() -> Self;
}

pub trait New_6: Sized {
    unsafe fn new() -> Self;
}

impl<T: Copy> gmock_actions::New for function_3<T>
where
    __policy_func<unsafe fn(*const __policy_storage) -> T>: New_3,
{
    #[inline(always)]
    unsafe fn new() -> Self { function_3::<T>::new() }
}

impl<T: Copy, U: Copy> gmock_actions::New for function_2<T, U>
where
    __policy_func<unsafe fn(*const __policy_storage, T) -> U>: New_2,
{
    #[inline(always)]
    unsafe fn new() -> Self { function_2::<T, U>::new() }
}

impl<T: Copy, U: Copy> gmock_actions::New for function<T, U>
where
    __policy_func<unsafe fn(T, U)>: New,
{
    #[inline(always)]
    unsafe fn new() -> Self { function::<T, U>::new() }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy, V: Copy> gmock_actions::New for function_4<T, U, V>
where
    __policy_func<unsafe fn(*const __policy_storage, T, U) -> V>: New_5,
{
    #[inline(always)]
    unsafe fn new() -> Self { function_4::<T, U, V>::new() }
}

#[cfg(feature = "v8")]
rt::forward!(function_6 as gmock_actions::New: new() -> Self = Self::new);

impl<T: Copy, U: Copy, V: Copy, W: Copy> gmock_actions::New for function_9<T, *mut U, *mut V, *mut W>
where
    __policy_func<unsafe fn(*const __policy_storage, T, *mut U, *mut V, *mut W)>: New_6,
{
    #[inline(always)]
    unsafe fn new() -> Self { function_9::<T, *mut U, *mut V, *mut W>::new() }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> gmock_actions::New for function_5<*const __policy_storage, T, U>
where
    __policy_func<unsafe fn(*const __policy_storage, T, U)>: New_4,
{
    #[inline(always)]
    unsafe fn new() -> Self { function_5::<*const __policy_storage, T, U>::new() }
}

pub trait NewCopy_2: Sized {
    unsafe fn new_copy(__f: Ptr<Self>) -> Self;
}

pub trait NewCopy_3: Sized {
    unsafe fn new_copy(__f: Ptr<Self>) -> Self;
}

pub trait NewCopy_4: Sized {
    unsafe fn new_copy(__f: Ptr<Self>) -> Self;
}

pub trait NewCopy: Sized {
    unsafe fn new_copy(__f: Ptr<Self>) -> Self;
}

pub trait NewCopy_5: Sized {
    unsafe fn new_copy(__f: Ptr<Self>) -> Self;
}

pub trait NewCopy_6: Sized {
    unsafe fn new_copy(__f: Ptr<Self>) -> Self;
}

pub trait NewCopy_7: Sized {
    unsafe fn new_copy(__f: Ptr<Self>) -> Self;
}

impl<T: Copy> NewWithZone<Ptr<function_3<T>>, false, (), (), (), false> for function_3<T>
where
    __policy_func<unsafe fn(*const __policy_storage) -> T>: NewCopy_2,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<function_3<T>>) -> Self { function_3::<T>::new_copy(other) }
}

impl<T: Copy, U: Copy> NewWithZone<Ptr<function_2<T, U>>, false, (), (), (), false> for function_2<T, U>
where
    __policy_func<unsafe fn(*const __policy_storage, T) -> U>: NewCopy_3,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<function_2<T, U>>) -> Self { function_2::<T, U>::new_copy(other) }
}

impl<T: Copy, U: Copy, V: Copy> NewWithZone<Ptr<function_4<T, U, V>>, false, (), (), (), false> for function_4<T, U, V>
where
    __policy_func<unsafe fn(*const __policy_storage, T, U) -> V>: NewCopy_4,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<function_4<T, U, V>>) -> Self { function_4::<T, U, V>::new_copy(other) }
}

impl<T: Copy, U: Copy> NewWithZone<Ptr<function<T, U>>, false, (), (), (), false> for function<T, U>
where
    __policy_func<unsafe fn(T, U)>: NewCopy,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<function<T, U>>) -> Self { function::<T, U>::new_copy(other) }
}

#[cfg(feature = "v8")]
rt::forward!(function_6 as NewWithZone<Ptr<function_6>, false, (), (), (), false>: new(other: Ptr<function_6>) -> Self = Self::new_copy);

impl<T: Copy, U: Copy> NewWithZone<Ptr<function_5<*const __policy_storage, T, U>>, false, (), (), (), false>
    for function_5<*const __policy_storage, T, U>
where
    __policy_func<unsafe fn(*const __policy_storage, T, U)>: NewCopy_5,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<function_5<*const __policy_storage, T, U>>) -> Self {
        function_5::<*const __policy_storage, T, U>::new_copy(other)
    }
}

impl<T: Copy, U: Copy, V: Copy> NewWithZone<Ptr<function_7<*mut T, U, V>>, false, (), (), (), false>
    for function_7<*mut T, U, V>
where
    __policy_func<unsafe fn(*const __policy_storage, *mut T, U, V)>: NewCopy_6,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<function_7<*mut T, U, V>>) -> Self { function_7::<*mut T, U, V>::new_copy(other) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    NewWithZone<Ptr<function_9<*mut T, *mut U, *mut V, *mut W>>, false, (), (), (), false>
    for function_9<*mut T, *mut U, *mut V, *mut W>
where
    __policy_func<unsafe fn(*const __policy_storage, *mut T, *mut U, *mut V, *mut W)>: NewCopy_7,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<function_9<*mut T, *mut U, *mut V, *mut W>>) -> Self {
        function_9::<*mut T, *mut U, *mut V, *mut W>::new_copy(other)
    }
}

pub trait NewMove_2: Sized {
    unsafe fn new_move(__f: Ptr<Self>) -> Self;
}

pub trait NewMove: Sized {
    unsafe fn new_move(__f: Ptr<Self>) -> Self;
}

pub trait NewMove_3: Sized {
    unsafe fn new_move(__f: Ptr<Self>) -> Self;
}

pub trait NewMove_4: Sized {
    unsafe fn new_move(__f: Ptr<Self>) -> Self;
}

pub trait NewMove_5: Sized {
    unsafe fn new_move(__f: Ptr<Self>) -> Self;
}

impl<T: Copy, U: Copy> gmock_actions::NewMove for function_2<T, U>
where
    __policy_func<unsafe fn(*const __policy_storage, T) -> U>: NewMove_2,
{
    #[inline(always)]
    unsafe fn new_move(other: Ptr<function_2<T, U>>) -> Self { function_2::<T, U>::new_move(other) }
}

impl<T: Copy> gmock_actions::NewMove for function_3<T>
where
    __policy_func<unsafe fn(*const __policy_storage) -> T>: NewMove_3,
{
    #[inline(always)]
    unsafe fn new_move(other: Ptr<function_3<T>>) -> Self { function_3::<T>::new_move(other) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> gmock_actions::NewMove for function_4<*mut v8_isolate::Isolate, T, U>
where
    __policy_func<unsafe fn(*const __policy_storage, *mut v8_isolate::Isolate, T) -> U>: NewMove_4,
{
    #[inline(always)]
    unsafe fn new_move(other: Ptr<function_4<*mut v8_isolate::Isolate, T, U>>) -> Self {
        function_4::<*mut v8_isolate::Isolate, T, U>::new_move(other)
    }
}

#[cfg(feature = "v8")]
rt::forward!(function_6 as gmock_actions::NewMove: new_move(other: Ptr<function_6>) -> Self = Self::new_move);

#[cfg(not(feature = "libv8.so"))]
pub trait ConstructProcessCrashClosure<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait ConstructFn_2<T, _Fp>: Sized {
    unsafe fn construct(&self, __f: _Fp);
}

pub trait ConstructPickRelatedClosure<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait ConstructAnalyzeClosure<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait ConstructTestBodyClosureStdFunctionAdaptor_2<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait ConstructAddClosure<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait ConstructFn<_Fp>: Sized {
    unsafe fn construct(&self, __f: _Fp);
}

pub trait ConstructGetKeywordValuesFromLocaleClosure<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait Construct<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait ConstructUsize<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait ConstructTestBodyClosureStdFunctionAdaptor<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

#[cfg(not(feature = "libv8.so"))]
pub trait ConstructFn_3<T, _Fp>: Sized {
    unsafe fn construct(&self, __f: T);
}

pub trait ConstructIncrementOrDecrementClosure<const N: u8, _Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait ConstructGenerateArrayLengthClosure<T, _Fp>: Sized {
    unsafe fn construct(&self, __f: T);
}

pub trait ConstructFuzzOneClosure<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait ConstructTestBodyClosure_3<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait ConstructTestBodyClosureStdFunctionAdaptor_3<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait ConstructGenerateMacroFunctionDeclarationClosure<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait ConstructTestBodyClosure<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait ConstructGenerateAsyncFromSyncIteratorPrototypeReturnImplClosure<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait ConstructGenerateGetPropertyImplClosure<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait ConstructTestBodyClosure_2<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

#[cfg(feature = "redline")]
rt::forward!(function_2<*const string> as ConstructRunClosure<RunClosure>: construct(&self, __f: Ptr<RunClosure>) = Self::construct_from_run_closure);
#[cfg(feature = "redline")]
rt::forward!(function_2<*const string> as ConstructRunClosure<ShellReduceClosure>: construct(&self, __f: Ptr<ShellReduceClosure>) = Self::construct_from_reduce_closure);
#[cfg(feature = "redline")]
rt::forward!(function_2<*const string> as ConstructRunClosure<ShellReduceClosure_2>: construct(&self, __f: Ptr<ShellReduceClosure_2>) = Self::construct_from_reduce_closure_2);

pub trait NewMoveReduceClosure: Sized {
    unsafe fn new_move(other: Ptr<Self>) -> Self;
}

pub trait NewMoveActionAdaptor<T>: Sized {
    unsafe fn new_move(other: T) -> Self;
}

pub trait ConstructRunClosure<_Fp>: Sized {
    unsafe fn construct(&self, __f: Ptr<_Fp>);
}

pub trait Destroy_3: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_7: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_5: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_9: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_4: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_6: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_8: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_10: Sized {
    unsafe fn destroy(&self);
}

pub trait CallWithArgsNode<T, U>: Sized {
    unsafe fn call(&self, __args: T) -> U;
}

pub trait CallWithArgsSmi<T, U, V, W>: Sized {
    unsafe fn call(&self, __args: Ptr<T>, __args_2: Ptr<U>, __args_3: V) -> W;
}

pub trait CallWithArgs<T>: Sized {
    unsafe fn call(&self, __args: T);
}

pub trait CallWithArgsContext<T, U>: Sized {
    unsafe fn call(&self, __args: T, __args_2: U);
}

pub trait CallWithArgsOstream<T, U>: Sized {
    unsafe fn call(&self, __args: T, __args_2: U, __args_3: U);
}

pub trait CallWithArgsNativeContext<T, U, V, W>: Sized {
    unsafe fn call(&self, __args: Ptr<T>, __args_2: U, __args_3: V, __args_4: W);
}

#[inline]
pub unsafe fn eq_ptrrtcvoid<_Rp: Copy, T: Copy>(__f: Ptr<function_2<T, _Rp>>, p2: Ptr<rt::c_void>) -> bool {
    !__f.to_bool()
}

#[inline]
pub unsafe fn eq_2<T: Copy>(__f: Ptr<function_3<T>>, p2: Ptr<rt::c_void>) -> bool { !__f.to_bool() }

#[inline]
pub unsafe fn eq_ptrrtcvoid_2<T: Copy, U: Copy, V: Copy>(__f: Ptr<function_5<T, U, V>>, p2: Ptr<rt::c_void>) -> bool {
    !__f.to_bool()
}

#[inline]
pub unsafe fn eq<T: Copy, U: Copy>(__f: Ptr<function<T, U>>, p2: Ptr<rt::c_void>) -> bool { !__f.to_bool() }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn eq_fn<_Rp: Copy, T: Copy>(
    __f: Ptr<function_4<*mut v8_isolate::Isolate, T, _Rp>>,
    p2: Ptr<rt::c_void>,
) -> bool {
    !__f.to_bool()
}

#[inline]
pub unsafe fn eq_3<T: Copy, U: Copy, V: Copy>(__f: Ptr<function_7<*mut T, U, V>>, p2: Ptr<rt::c_void>) -> bool {
    !__f.to_bool()
}

impl<T: Copy, T_2: Copy> gmock_actions::Eq<T> for Ptr<function_3<T_2>> {
    #[inline(always)]
    unsafe fn eq(__f: Self, p2: Ptr<rt::c_void>) -> bool { eq_2::<T_2>(__f, p2) }
}

impl<T: Copy, U: Copy, V: Copy> Eq_2 for Ptr<function_5<T, U, V>> {
    #[inline(always)]
    unsafe fn eq(__f: Self, p2: Ptr<rt::c_void>) -> bool { eq_ptrrtcvoid_2::<T, U, V>(__f, p2) }
}

impl<T: Copy, U: Copy> Eq_2 for Ptr<function<T, U>> {
    #[inline(always)]
    unsafe fn eq(__f: Self, p2: Ptr<rt::c_void>) -> bool { eq::<T, U>(__f, p2) }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<function_6> as gmock_actions::Eq<()>: eq(__f: Self, p2: Ptr<rt::c_void>) -> bool = crate::test_::unittests::copies::lib::functional::eq_fn);

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn swap<T: Copy>(__x: Ptr<function_3<TNode<T>>>, __y: Ptr<function_3<TNode<T>>>) { __x.swap(__y); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashPtr<A0> {
    pub _empty: u8,
    pub _of: PhantomData<A0>,
}

impl<T: Copy> HashPtr<Ptr<T>> {
    #[inline]
    pub unsafe fn call(self, __v: Ptr<T>) -> usize {
        let mut u = rt::room::<CallUnion<Ptr<T>>>();
        u.__t = __v;
        __hash_memory(u.p().raw() as *const rt::c_void, size_of::<CallUnion<Ptr<T>>>())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallUnion<A0> {
    pub __t: A0,
}

impl<A0: Copy> CallUnion<A0> {
    #[inline(always)]
    pub unsafe fn __a(&self) -> Ptr<usize> { Ptr::new(&raw const self.__t as *mut usize) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl_2<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

impl<_Tp: Copy> __hash_impl_2<_Tp> {
    #[inline]
    pub unsafe fn call(self, __v: _Tp) -> usize
    where
        __hash_impl<_Tp>: Call<_Tp>,
    {
        <__hash_impl<_Tp> as Call<_Tp>>::call(&__hash_impl::<_Tp> { _empty: 0, _of: PhantomData }, __v)
    }
}

pub trait Call<_Tp>: Sized {
    unsafe fn call(&self, __v: _Tp) -> usize;
}

#[cfg(feature = "v8")]
rt::forward!(__hash_impl_2<Builtin> as CallWithValue<Builtin>: call(self, __v: Builtin) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(__hash_impl_2<InstanceType> as CallWithValue<InstanceType>: call(self, __v: InstanceType) -> usize = Self::call);

#[cfg(feature = "testing")]
impl CallWithValue<u32> for __hash_impl_2<u32> {
    #[inline(always)]
    unsafe fn call(&self, __v: u32) -> usize { __hash_impl_2::<u32>::call(*self, __v) }
}

#[cfg(feature = "unittests")]
rt::forward!(__hash_impl_2<InlineCacheState> as CallWithValue<InlineCacheState>: call(self, __v: InlineCacheState) -> usize = Self::call_inline_cache_state);
#[cfg(feature = "unittests")]
rt::forward!(__hash_impl_2<ScriptType> as CallWithValue<ScriptType>: call(self, __v: ScriptType) -> usize = Self::call_script_type);
#[cfg(feature = "v8")]
rt::forward!(__hash_impl_2<Bytecode> as CallWithValue<Bytecode>: call(self, __v: Bytecode) -> usize = Self::call_bytecode);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

impl<_Tp: Copy> __hash_impl<_Tp> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Self) -> Ptr<Self> { self.p() }
}

impl __hash_impl<usize> {
    #[inline]
    pub unsafe fn call(self, __v: usize) -> usize { __v }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_impl<i32> as Call<i32>: call(self, __v: i32) -> usize = Self::call);
#[cfg(feature = "cctest")]
rt::forward!(__hash_impl<isize> as Call<isize>: call(self, __v: isize) -> usize = Self::call);
#[cfg(feature = "v8")]
rt::forward!(__hash_impl<u32> as Call<u32>: call(self, __v: u32) -> usize = Self::call);

impl Call<usize> for __hash_impl<usize> {
    #[inline(always)]
    unsafe fn call(&self, __v: usize) -> usize { __hash_impl::<usize>::call(*self, __v) }
}

#[cfg(feature = "v8")]
rt::forward!(__hash_impl<u16> as Call<u16>: call(self, __v: u16) -> usize = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

impl<_Tp: Copy> hash<_Tp> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_move(&self, other: Self) -> Ptr<Self> {
        self.p().cast::<__hash_impl<_Tp>>().assign_move(__hash_impl::<_Tp> { _empty: 0, _of: PhantomData });
        self.p()
    }
}

rt::derives!(hash<usize> as __hash_impl<usize>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __identity {
    pub _empty: u8,
}

impl __identity {
    #[inline]
    pub unsafe fn call<T: Copy>(self, __t: Ptr<T>) -> Ptr<T> { __t }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct identity {
    pub _empty: u8,
}

impl identity {
    #[inline]
    pub unsafe fn call<T: Copy>(self, __t: Ptr<T>) -> Ptr<T> { __t }
}

#[inline]
pub unsafe fn invoke_6<_Fn: Copy, T: Copy>(__f: Ptr<T>)
where
    Ptr<T>: InvokeExecuteMainThreadWhileParkedClosure<_Fn>,
{
    <Ptr<T> as InvokeExecuteMainThreadWhileParkedClosure<_Fn>>::__invoke(__f);
}

#[inline]
pub unsafe fn invoke<
    _Fn: Copy,
    _Args0: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
    T2_5: Copy,
    T2_6: Copy,
    T2_7: Copy,
    T2_8: Copy,
>(
    __f: T,
    __args: U,
) -> V
where
    T: InvokeHashEqHash<U, V, _Fn, _Args0, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8>,
{
    <T as InvokeHashEqHash<U, V, _Fn, _Args0, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8>>::__invoke(
        __f, __args,
    )
}

#[inline]
pub unsafe fn invoke_move<_Args0: Copy, _Args1: Copy, T: Copy>(__f: Ptr<T>, __args: _Args0, __args_2: _Args1)
where
    Ptr<T>: InvokeGetBufferSizeAndAlignmentForClosure<_Args0, _Args1>,
{
    <Ptr<T> as InvokeGetBufferSizeAndAlignmentForClosure<_Args0, _Args1>>::__invoke(__f, __args, __args_2);
}

#[inline]
pub unsafe fn invoke_2(__f: impl Fn() + Copy) { __invoke_closure_8(__f); }

#[inline]
pub unsafe fn invoke_3<_Fn: Copy, _Args0: Copy, T: Copy, U: Copy>(__f: Ptr<T>, __args: U)
where
    Ptr<T>: InvokeHandleReplacementFieldClosure<U, _Fn, _Args0, ()>,
{
    <Ptr<T> as InvokeHandleReplacementFieldClosure<U, _Fn, _Args0, ()>>::__invoke(__f, __args);
}

#[inline]
pub unsafe fn invoke_ref<_Args0: Copy, _Args1: Copy, _Args2: Copy, T: Copy, U: Copy>(
    __f: Ptr<T>,
    __args: _Args0,
    __args_2: _Args1,
    __args_3: U,
) where
    Ptr<T>: InvokePrintCorpusValueClosure<_Args0, _Args1, U, _Args2>,
{
    <Ptr<T> as InvokePrintCorpusValueClosure<_Args0, _Args1, U, _Args2>>::__invoke(__f, __args, __args_2, __args_3);
}

#[inline]
pub unsafe fn invoke_closure<T: Copy>(__f: impl Fn(Ptr<T>) + Copy, __args: Ptr<T>) { __invoke_ptr_2(__f, __args); }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn invoke_canonical_equality<T: Copy, U: Copy>(
    __f: Ptr<rt::MemberFn>,
    __args: Ptr<CanonicalEquality>,
    __args_2: T,
    __args_3: T,
) -> bool
where
    Ptr<rt::MemberFn>:
        InvokeAnalyzeClosure<Ptr<CanonicalEquality>, T, T, bool, Ptr<Ptr<CanonicalEquality>>, Ptr<U>, Ptr<U>>,
{
    <Ptr<rt::MemberFn> as InvokeAnalyzeClosure<
        Ptr<CanonicalEquality>,
        T,
        T,
        bool,
        Ptr<Ptr<CanonicalEquality>>,
        Ptr<U>,
        Ptr<U>,
    >>::__invoke(__f, __args, __args_2, __args_3)
}

#[inline]
pub unsafe fn invoke_5<T: Copy, U: Copy>(__f: Ptr<T>) -> U
where
    Ptr<T>: Invoke<U>,
{
    <Ptr<T> as Invoke<U>>::__invoke(__f)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn invoke_js_function_ref<T: Copy, U: Copy>(
    ret: Ptr<T>,
    __f: Ptr<U>,
    __args: JSFunctionRef,
    __args_2: Ptr<ValueNode>,
    __args_3: Ptr<ValueNode>,
    __args_4: Ptr<ValueNode>,
    __args_5: Ptr<ValueNode>,
    __args_6: Ptr<ValueNode>,
    __args_7: Ptr<ValueNode>,
) where
    Ptr<T>: InvokeTryReduceArrayForEachClosure<U, Ptr<U>>,
{
    <Ptr<T> as InvokeTryReduceArrayForEachClosure<U, Ptr<U>>>::__invoke(
        ret, __f, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    );
}

#[inline]
pub unsafe fn invoke_4<_Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(__f: T, __args: U, __args_2: U) -> V
where
    T: InvokeGetArgumentValuesAsTupleClosure<U, U, V, Ptr<W>, _Args0, _Args0, (), 0, 0, 0, 0, 0, 0>,
{
    <T as InvokeGetArgumentValuesAsTupleClosure<U, U, V, Ptr<W>, _Args0, _Args0, (), 0, 0, 0, 0, 0, 0>>::__invoke(
        __f, __args, __args_2,
    )
}

#[inline]
pub unsafe fn invoke_fn<T: Copy>(ret: Ptr<T>, __f: Ptr<function<*mut T>>) { __invoke_fn_function(ret, __f); }

pub trait InvokeHandleReplacementFieldClosure<T, _Args0, _Args1, U>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T);
}

pub trait InvokeAnalyzeClosure<T, U, V, W, _Args1, _Args2, _Args3>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U, __args_4: V) -> W;
}

pub trait InvokeExecuteMainThreadWhileParkedClosure<_Args0>: Sized {
    unsafe fn __invoke(__args: Self);
}

pub trait InvokeGetBufferSizeAndAlignmentForClosure<_Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2);
}

pub trait InvokePrintCorpusValueClosure<_Args1, _Args2, T, _Args3>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2, __args_4: T);
}

pub trait Invoke<T>: Sized {
    unsafe fn __invoke(__args: Self) -> T;
}

#[cfg(feature = "v8")]
pub trait InvokeTryReduceArrayForEachClosure<T, _Args0>: Sized {
    unsafe fn __invoke(
        ret: Self,
        __args: _Args0,
        __args_2: JSFunctionRef,
        __args_3: Ptr<ValueNode>,
        __args_4: Ptr<ValueNode>,
        __args_5: Ptr<ValueNode>,
        __args_6: Ptr<ValueNode>,
        __args_7: Ptr<ValueNode>,
        __args_8: Ptr<ValueNode>,
    );
}

// Arithmetic operations

#[repr(C)]
#[derive(Clone, Copy)]
pub struct plus<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

#[cfg(feature = "unittests")]
rt::forward!(plus<u32> as CallWithU32<u32>: call(self, __x: u32, __y: u32) -> u32 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(plus<u16> as CallWithU32<u16>: call(self, __x: u16, __y: u16) -> u16 = Self::call);

// Comparison operations

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

#[cfg(feature = "unittests")]
pub type EqualToI32 = equal_to<DictionaryEntry<vector<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
pub type EqualToU8 = equal_to<DictionaryEntry<vector<u8, allocator<u8>>>>;

#[cfg(feature = "unittests")]
pub type EqualToU16 = equal_to<DictionaryEntry<vector<u16, allocator<u16>>>>;

impl<_Tp: Copy> equal_to<_Tp> {
    #[inline]
    pub unsafe fn assign(&self, other: Self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn assign_move(&self, other: Self) -> Ptr<Self> { self.p() }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call<T: Copy>(self, __x: T, __y: T) -> bool
    where
        T: EqWithLhs,
    {
        <T as EqWithLhs>::eq(__x, __y)
    }

    #[inline]
    pub unsafe fn call_4<T: Copy, U: Copy>(self, __x: T, __y: T) -> bool
    where
        T: Eq<U>,
    {
        <T as Eq<U>>::eq(__x, __y)
    }

    #[inline]
    pub unsafe fn call_3<T: Copy, U: Copy>(self, __x: _Tp, __y: _Tp) -> bool
    where
        _Tp: logging::EqWithLhs<T, U>,
    {
        <_Tp as logging::EqWithLhs<T, U>>::eq(__x, __y)
    }
}

#[cfg(feature = "v8")]
pub type EqualToSharedFunctionInfo = equal_to<pair<Tagged<SharedFunctionInfo>, Tagged<AbstractCode>>>;

impl<T: Copy> equal_to<Ptr<T>> {
    #[inline]
    pub unsafe fn call_2(self, __x: Ptr<T>, __y: Ptr<T>) -> bool { __x == __y }
}

impl equal_to<i32> {
    #[inline]
    pub unsafe fn call_2(self, __x: i32, __y: i32) -> bool { __x == __y }
}

impl<T: Copy, U: Copy> equal_to<pair<T, U>> {
    #[inline]
    pub unsafe fn call_pair(self, __x: pair<T, U>, __y: pair<T, U>) -> bool
    where
        pair<T, U>: algorithm::Eq<T, U>,
    {
        <pair<T, U> as algorithm::Eq<T, U>>::eq(__x, __y)
    }
}

impl equal_to<string> {
    #[inline]
    pub unsafe fn call_string(self, __x: Ptr<string>, __y: Ptr<string>) -> bool { crate::lib::string::eq(__x, __y) }
}

impl equal_to<u8> {
    #[inline]
    pub unsafe fn call_2(self, __x: u8, __y: u8) -> bool { __x == __y }
}

impl equal_to<u32> {
    #[inline]
    pub unsafe fn call_2(self, __x: u32, __y: u32) -> bool { __x == __y }
}

impl equal_to<usize> {
    #[inline]
    pub unsafe fn call_usize(self, __x: usize, __y: usize) -> bool { __x == __y }
}

impl equal_to<u16> {
    #[inline]
    pub unsafe fn call_2(self, __x: u16, __y: u16) -> bool { __x == __y }
}

#[cfg(feature = "v8")]
impl<T: Copy> equal_to<Tagged<T>> {
    #[inline]
    pub unsafe fn call_tagged(self, __x: Tagged<T>, __y: Tagged<T>) -> bool { __x.base.base.eq(__y.base.base) }
}

#[cfg(feature = "v8")]
impl<T: Copy> equal_to<V<T>> {
    #[inline]
    pub unsafe fn call_v(self, __x: V<T>, __y: V<T>) -> bool { __x.eq(__y.base) }
}

pub trait Eq<ContainerT>: Sized {
    unsafe fn eq(lhs: Self, rhs: Self) -> bool;
}

#[cfg(feature = "unittests")]
rt::forward!(equal_to<FastTypeIdType> as operator::Call<FastTypeIdType>: call(self, __x: FastTypeIdType, __y: FastTypeIdType) -> bool = Self::call::<FastTypeIdType>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<tuple_3<Ptr<ValueNode>>> as operator::Call<Ptr<tuple_3<Ptr<ValueNode>>>>: call(self, __x: Ptr<tuple_3<Ptr<ValueNode>>>, __y: Ptr<tuple_3<Ptr<ValueNode>>>) -> bool = Self::call::<Ptr<tuple_3<Ptr<ValueNode>>>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ExternalReference> as operator::Call<ExternalReference>: call(self, __x: ExternalReference, __y: ExternalReference) -> bool = Self::call::<ExternalReference>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<TransitionAndStoreElementParameters> as operator::Call<Ptr<TransitionAndStoreElementParameters>>: call(self, __x: Ptr<TransitionAndStoreElementParameters>, __y: Ptr<TransitionAndStoreElementParameters>) -> bool = Self::call::<Ptr<TransitionAndStoreElementParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<TransitionAndStoreNonNumberElementParameters> as operator::Call<Ptr<TransitionAndStoreNonNumberElementParameters>>: call(self, __x: Ptr<TransitionAndStoreNonNumberElementParameters>, __y: Ptr<TransitionAndStoreNonNumberElementParameters>) -> bool = Self::call::<Ptr<TransitionAndStoreNonNumberElementParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<TransitionAndStoreNumberElementParameters> as operator::Call<TransitionAndStoreNumberElementParameters>: call(self, __x: TransitionAndStoreNumberElementParameters, __y: TransitionAndStoreNumberElementParameters) -> bool = Self::call::<TransitionAndStoreNumberElementParameters>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<AllocateParameters> as operator::Call<Ptr<AllocateParameters>>: call(self, __x: Ptr<AllocateParameters>, __y: Ptr<AllocateParameters>) -> bool = Self::call::<Ptr<AllocateParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<AssertNotNullParameters> as operator::Call<Ptr<AssertNotNullParameters>>: call(self, __x: Ptr<AssertNotNullParameters>, __y: Ptr<AssertNotNullParameters>) -> bool = Self::call::<Ptr<AssertNotNullParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<AssertParameters> as operator::Call<Ptr<AssertParameters>>: call(self, __x: Ptr<AssertParameters>, __y: Ptr<AssertParameters>) -> bool = Self::call::<Ptr<AssertParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<AtomicLoadParameters> as operator::Call<AtomicLoadParameters>: call(self, __x: AtomicLoadParameters, __y: AtomicLoadParameters) -> bool = Self::call::<AtomicLoadParameters>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<AtomicOpParameters> as operator::Call<AtomicOpParameters>: call(self, __x: AtomicOpParameters, __y: AtomicOpParameters) -> bool = Self::call::<AtomicOpParameters>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<AtomicStoreParameters> as operator::Call<AtomicStoreParameters>: call(self, __x: AtomicStoreParameters, __y: AtomicStoreParameters) -> bool = Self::call::<AtomicStoreParameters>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<BigIntOperationParameters> as operator::Call<Ptr<BigIntOperationParameters>>: call(self, __x: Ptr<BigIntOperationParameters>, __y: Ptr<BigIntOperationParameters>) -> bool = Self::call::<Ptr<BigIntOperationParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<BranchParameters> as operator::Call<Ptr<BranchParameters>>: call(self, __x: Ptr<BranchParameters>, __y: Ptr<BranchParameters>) -> bool = Self::call::<Ptr<BranchParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CallRuntimeParameters> as operator::Call<Ptr<CallRuntimeParameters>>: call(self, __x: Ptr<CallRuntimeParameters>, __y: Ptr<CallRuntimeParameters>) -> bool = Self::call::<Ptr<CallRuntimeParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CheckBoundsParameters> as operator::Call<Ptr<CheckBoundsParameters>>: call(self, __x: Ptr<CheckBoundsParameters>, __y: Ptr<CheckBoundsParameters>) -> bool = Self::call::<Ptr<CheckBoundsParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CheckFloat64HoleParameters> as operator::Call<Ptr<CheckFloat64HoleParameters>>: call(self, __x: Ptr<CheckFloat64HoleParameters>, __y: Ptr<CheckFloat64HoleParameters>) -> bool = Self::call::<Ptr<CheckFloat64HoleParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CheckHomomorphicParameters> as operator::Call<Ptr<CheckHomomorphicParameters>>: call(self, __x: Ptr<CheckHomomorphicParameters>, __y: Ptr<CheckHomomorphicParameters>) -> bool = Self::call::<Ptr<CheckHomomorphicParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CheckIfParameters> as operator::Call<Ptr<CheckIfParameters>>: call(self, __x: Ptr<CheckIfParameters>, __y: Ptr<CheckIfParameters>) -> bool = Self::call::<Ptr<CheckIfParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CheckMapsParameters> as operator::Call<Ptr<CheckMapsParameters>>: call(self, __x: Ptr<CheckMapsParameters>, __y: Ptr<CheckMapsParameters>) -> bool = Self::call::<Ptr<CheckMapsParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CheckMinusZeroParameters> as operator::Call<Ptr<CheckMinusZeroParameters>>: call(self, __x: Ptr<CheckMinusZeroParameters>, __y: Ptr<CheckMinusZeroParameters>) -> bool = Self::call::<Ptr<CheckMinusZeroParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CheckParameters> as operator::Call<Ptr<CheckParameters>>: call(self, __x: Ptr<CheckParameters>, __y: Ptr<CheckParameters>) -> bool = Self::call::<Ptr<CheckParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CheckTaggedInputParameters> as operator::Call<Ptr<CheckTaggedInputParameters>>: call(self, __x: Ptr<CheckTaggedInputParameters>, __y: Ptr<CheckTaggedInputParameters>) -> bool = Self::call::<Ptr<CheckTaggedInputParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CloneObjectParameters> as operator::Call<Ptr<CloneObjectParameters>>: call(self, __x: Ptr<CloneObjectParameters>, __y: Ptr<CloneObjectParameters>) -> bool = Self::call::<Ptr<CloneObjectParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ConstructParameters> as operator::Call<Ptr<ConstructParameters>>: call(self, __x: Ptr<ConstructParameters>, __y: Ptr<ConstructParameters>) -> bool = Self::call::<Ptr<ConstructParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ContextAccess> as operator::Call<Ptr<ContextAccess>>: call(self, __x: Ptr<ContextAccess>, __y: Ptr<ContextAccess>) -> bool = Self::call::<Ptr<ContextAccess>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CreateArrayIteratorParameters> as operator::Call<Ptr<CreateArrayIteratorParameters>>: call(self, __x: Ptr<CreateArrayIteratorParameters>, __y: Ptr<CreateArrayIteratorParameters>) -> bool = Self::call::<Ptr<CreateArrayIteratorParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CreateArrayParameters> as operator::Call<Ptr<CreateArrayParameters>>: call(self, __x: Ptr<CreateArrayParameters>, __y: Ptr<CreateArrayParameters>) -> bool = Self::call::<Ptr<CreateArrayParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CreateBoundFunctionParameters> as operator::Call<Ptr<CreateBoundFunctionParameters>>: call(self, __x: Ptr<CreateBoundFunctionParameters>, __y: Ptr<CreateBoundFunctionParameters>) -> bool = Self::call::<Ptr<CreateBoundFunctionParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CreateCollectionIteratorParameters> as operator::Call<Ptr<CreateCollectionIteratorParameters>>: call(self, __x: Ptr<CreateCollectionIteratorParameters>, __y: Ptr<CreateCollectionIteratorParameters>) -> bool = Self::call::<Ptr<CreateCollectionIteratorParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CreateFunctionContextParameters> as operator::Call<Ptr<CreateFunctionContextParameters>>: call(self, __x: Ptr<CreateFunctionContextParameters>, __y: Ptr<CreateFunctionContextParameters>) -> bool = Self::call::<Ptr<CreateFunctionContextParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CreateGeneratorObjectParameters> as operator::Call<Ptr<CreateGeneratorObjectParameters>>: call(self, __x: Ptr<CreateGeneratorObjectParameters>, __y: Ptr<CreateGeneratorObjectParameters>) -> bool = Self::call::<Ptr<CreateGeneratorObjectParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CreateLiteralParameters> as operator::Call<Ptr<CreateLiteralParameters>>: call(self, __x: Ptr<CreateLiteralParameters>, __y: Ptr<CreateLiteralParameters>) -> bool = Self::call::<Ptr<CreateLiteralParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<DefineNamedOwnPropertyParameters> as operator::Call<Ptr<DefineNamedOwnPropertyParameters>>: call(self, __x: Ptr<DefineNamedOwnPropertyParameters>, __y: Ptr<DefineNamedOwnPropertyParameters>) -> bool = Self::call::<Ptr<DefineNamedOwnPropertyParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ElementAccess> as operator::Call<Ptr<ElementAccess>>: call(self, __x: Ptr<ElementAccess>, __y: Ptr<ElementAccess>) -> bool = Self::call::<Ptr<ElementAccess>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ElementsTransition> as operator::Call<Ptr<ElementsTransition>>: call(self, __x: Ptr<ElementsTransition>, __y: Ptr<ElementsTransition>) -> bool = Self::call::<Ptr<ElementsTransition>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ElementsTransitionWithMultipleSources> as operator::Call<Ptr<ElementsTransitionWithMultipleSources>>: call(self, __x: Ptr<ElementsTransitionWithMultipleSources>, __y: Ptr<ElementsTransitionWithMultipleSources>) -> bool = Self::call::<Ptr<ElementsTransitionWithMultipleSources>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<EmbeddedHintParameter> as operator::Call<Ptr<EmbeddedHintParameter>>: call(self, __x: Ptr<EmbeddedHintParameter>, __y: Ptr<EmbeddedHintParameter>) -> bool = Self::call::<Ptr<EmbeddedHintParameter>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ExitMachineGraphParameters> as operator::Call<Ptr<ExitMachineGraphParameters>>: call(self, __x: Ptr<ExitMachineGraphParameters>, __y: Ptr<ExitMachineGraphParameters>) -> bool = Self::call::<Ptr<ExitMachineGraphParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<FastApiCallParameters> as operator::Call<Ptr<FastApiCallParameters>>: call(self, __x: Ptr<FastApiCallParameters>, __y: Ptr<FastApiCallParameters>) -> bool = Self::call::<Ptr<FastApiCallParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<FeedbackParameter> as operator::Call<Ptr<FeedbackParameter>>: call(self, __x: Ptr<FeedbackParameter>, __y: Ptr<FeedbackParameter>) -> bool = Self::call::<Ptr<FeedbackParameter>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<FeedbackSource> as operator::Call<FeedbackSource>: call(self, __x: FeedbackSource, __y: FeedbackSource) -> bool = Self::call::<FeedbackSource>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<FieldAccess> as operator::Call<Ptr<FieldAccess>>: call(self, __x: Ptr<FieldAccess>, __y: Ptr<FieldAccess>) -> bool = Self::call::<Ptr<FieldAccess>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ForInParameters> as operator::Call<Ptr<ForInParameters>>: call(self, __x: Ptr<ForInParameters>, __y: Ptr<ForInParameters>) -> bool = Self::call::<Ptr<ForInParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ForOfNextParameters> as operator::Call<Ptr<ForOfNextParameters>>: call(self, __x: Ptr<ForOfNextParameters>, __y: Ptr<ForOfNextParameters>) -> bool = Self::call::<Ptr<ForOfNextParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<FrameStateInfo> as operator::Call<Ptr<FrameStateInfo>>: call(self, __x: Ptr<FrameStateInfo>, __y: Ptr<FrameStateInfo>) -> bool = Self::call::<Ptr<FrameStateInfo>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<GetIteratorParameters> as operator::Call<Ptr<GetIteratorParameters>>: call(self, __x: Ptr<GetIteratorParameters>, __y: Ptr<GetIteratorParameters>) -> bool = Self::call::<Ptr<GetIteratorParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<GetTemplateObjectParameters> as operator::Call<Ptr<GetTemplateObjectParameters>>: call(self, __x: Ptr<GetTemplateObjectParameters>, __y: Ptr<GetTemplateObjectParameters>) -> bool = Self::call::<Ptr<GetTemplateObjectParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<GrowFastElementsParameters> as operator::Call<Ptr<GrowFastElementsParameters>>: call(self, __x: Ptr<GrowFastElementsParameters>, __y: Ptr<GrowFastElementsParameters>) -> bool = Self::call::<Ptr<GrowFastElementsParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<IfValueParameters> as operator::Call<Ptr<IfValueParameters>>: call(self, __x: Ptr<IfValueParameters>, __y: Ptr<IfValueParameters>) -> bool = Self::call::<Ptr<IfValueParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<JSWasmCallParameters> as operator::Call<Ptr<JSWasmCallParameters>>: call(self, __x: Ptr<JSWasmCallParameters>, __y: Ptr<JSWasmCallParameters>) -> bool = Self::call::<Ptr<JSWasmCallParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<LoadDictionaryFieldParameters> as operator::Call<Ptr<LoadDictionaryFieldParameters>>: call(self, __x: Ptr<LoadDictionaryFieldParameters>, __y: Ptr<LoadDictionaryFieldParameters>) -> bool = Self::call::<Ptr<LoadDictionaryFieldParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<LoadGlobalParameters> as operator::Call<Ptr<LoadGlobalParameters>>: call(self, __x: Ptr<LoadGlobalParameters>, __y: Ptr<LoadGlobalParameters>) -> bool = Self::call::<Ptr<LoadGlobalParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<LoadLaneParameters> as operator::Call<LoadLaneParameters>: call(self, __x: LoadLaneParameters, __y: LoadLaneParameters) -> bool = Self::call::<LoadLaneParameters>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<LoadTransformParameters> as operator::Call<LoadTransformParameters>: call(self, __x: LoadTransformParameters, __y: LoadTransformParameters) -> bool = Self::call::<LoadTransformParameters>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<NamedAccess> as operator::Call<Ptr<NamedAccess>>: call(self, __x: Ptr<NamedAccess>, __y: Ptr<NamedAccess>) -> bool = Self::call::<Ptr<NamedAccess>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<NewArgumentsElementsParameters> as operator::Call<Ptr<NewArgumentsElementsParameters>>: call(self, __x: Ptr<NewArgumentsElementsParameters>, __y: Ptr<NewArgumentsElementsParameters>) -> bool = Self::call::<Ptr<NewArgumentsElementsParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<NumberOperationParameters> as operator::Call<Ptr<NumberOperationParameters>>: call(self, __x: Ptr<NumberOperationParameters>, __y: Ptr<NumberOperationParameters>) -> bool = Self::call::<Ptr<NumberOperationParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ObjectAccess> as operator::Call<Ptr<ObjectAccess>>: call(self, __x: Ptr<ObjectAccess>, __y: Ptr<ObjectAccess>) -> bool = Self::call::<Ptr<ObjectAccess>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ParameterInfo> as operator::Call<Ptr<ParameterInfo>>: call(self, __x: Ptr<ParameterInfo>, __y: Ptr<ParameterInfo>) -> bool = Self::call::<Ptr<ParameterInfo>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<PropertyAccess> as operator::Call<Ptr<PropertyAccess>>: call(self, __x: Ptr<PropertyAccess>, __y: Ptr<PropertyAccess>) -> bool = Self::call::<Ptr<PropertyAccess>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<RelocatablePtrConstantInfo> as operator::Call<Ptr<RelocatablePtrConstantInfo>>: call(self, __x: Ptr<RelocatablePtrConstantInfo>, __y: Ptr<RelocatablePtrConstantInfo>) -> bool = Self::call::<Ptr<RelocatablePtrConstantInfo>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<SLVerifierHintParameters> as operator::Call<Ptr<SLVerifierHintParameters>>: call(self, __x: Ptr<SLVerifierHintParameters>, __y: Ptr<SLVerifierHintParameters>) -> bool = Self::call::<Ptr<SLVerifierHintParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ScopeInfoRef> as operator::Call<ScopeInfoRef>: call(self, __x: ScopeInfoRef, __y: ScopeInfoRef) -> bool = Self::call::<ScopeInfoRef>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<SelectParameters> as operator::Call<Ptr<SelectParameters>>: call(self, __x: Ptr<SelectParameters>, __y: Ptr<SelectParameters>) -> bool = Self::call::<Ptr<SelectParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<SetPrototypePropertiesParameters> as operator::Call<Ptr<SetPrototypePropertiesParameters>>: call(self, __x: Ptr<SetPrototypePropertiesParameters>, __y: Ptr<SetPrototypePropertiesParameters>) -> bool = Self::call::<Ptr<SetPrototypePropertiesParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<SparseInputMask> as operator::Call<Ptr<SparseInputMask>>: call(self, __x: Ptr<SparseInputMask>, __y: Ptr<SparseInputMask>) -> bool = Self::call::<Ptr<SparseInputMask>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<SpeculativeBigIntAsNParameters> as operator::Call<Ptr<SpeculativeBigIntAsNParameters>>: call(self, __x: Ptr<SpeculativeBigIntAsNParameters>, __y: Ptr<SpeculativeBigIntAsNParameters>) -> bool = Self::call::<Ptr<SpeculativeBigIntAsNParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<StackSlotRepresentation> as operator::Call<StackSlotRepresentation>: call(self, __x: StackSlotRepresentation, __y: StackSlotRepresentation) -> bool = Self::call::<StackSlotRepresentation>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<StoreGlobalParameters> as operator::Call<Ptr<StoreGlobalParameters>>: call(self, __x: Ptr<StoreGlobalParameters>, __y: Ptr<StoreGlobalParameters>) -> bool = Self::call::<Ptr<StoreGlobalParameters>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<StoreLaneParameters> as operator::Call<StoreLaneParameters>: call(self, __x: StoreLaneParameters, __y: StoreLaneParameters) -> bool = Self::call::<StoreLaneParameters>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<StoreRepresentation> as operator::Call<StoreRepresentation>: call(self, __x: StoreRepresentation, __y: StoreRepresentation) -> bool = Self::call::<StoreRepresentation>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<TypedStateValueInfo> as operator::Call<Ptr<TypedStateValueInfo>>: call(self, __x: Ptr<TypedStateValueInfo>, __y: Ptr<TypedStateValueInfo>) -> bool = Self::call::<Ptr<TypedStateValueInfo>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<UseInfo> as operator::Call<Ptr<UseInfo>>: call(self, __x: Ptr<UseInfo>, __y: Ptr<UseInfo>) -> bool = Self::call::<Ptr<UseInfo>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<WasmElementInfo> as operator::Call<Ptr<WasmElementInfo>>: call(self, __x: Ptr<WasmElementInfo>, __y: Ptr<WasmElementInfo>) -> bool = Self::call::<Ptr<WasmElementInfo>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<WasmFieldInfo> as operator::Call<Ptr<WasmFieldInfo>>: call(self, __x: Ptr<WasmFieldInfo>, __y: Ptr<WasmFieldInfo>) -> bool = Self::call::<Ptr<WasmFieldInfo>>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<WasmTypeCheckConfig> as operator::Call<WasmTypeCheckConfig>: call(self, __x: WasmTypeCheckConfig, __y: WasmTypeCheckConfig) -> bool = Self::call::<WasmTypeCheckConfig>);
#[cfg(feature = "v8")]
rt::forward!(equal_to<bool> as operator::Call<bool>: call(self, __x: bool, __y: bool) -> bool = Self::call_bool);

impl<T: Copy> operator::Call<Ptr<T>> for equal_to<Ptr<T>> {
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<T>, __y: Ptr<T>) -> bool { equal_to::<Ptr<T>>::call_2(*self, __x, __y) }
}

#[cfg(feature = "unittests")]
rt::forward!(equal_to<f64> as operator::Call<f64>: call(self, __x: f64, __y: f64) -> bool = Self::call_f64);
#[cfg(feature = "unittests")]
rt::forward!(equal_to<f32> as operator::Call<f32>: call(self, __x: f32, __y: f32) -> bool = Self::call_f32);

#[cfg(feature = "unittests")]
impl<T: Copy> operator::Call<Ptr<DictionaryEntry<T>>> for equal_to<DictionaryEntry<T>>
where
    Ptr<DictionaryEntry<T>>: Eq<T>,
{
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<DictionaryEntry<T>>, __y: Ptr<DictionaryEntry<T>>) -> bool {
        equal_to::<DictionaryEntry<T>>::call_4::<Ptr<DictionaryEntry<T>>, T>(*self, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(equal_to<ZoneCompactSet<MapRef>> as operator::Call<ZoneCompactSet<MapRef>>: call(self, __x: ZoneCompactSet<MapRef>, __y: ZoneCompactSet<MapRef>) -> bool = Self::call_4::<ZoneCompactSet<MapRef>, MapRef>);

impl operator::Call<i32> for equal_to<i32> {
    #[inline(always)]
    unsafe fn call(&self, __x: i32, __y: i32) -> bool { equal_to::<i32>::call_2(*self, __x, __y) }
}

#[cfg(feature = "unittests")]
rt::forward!(equal_to<i64> as operator::Call<i64>: call(self, __x: i64, __y: i64) -> bool = Self::call_i64);
#[cfg(feature = "v8")]
rt::forward!(equal_to<isize> as operator::Call<isize>: call(self, __x: isize, __y: isize) -> bool = Self::call_isize);
#[cfg(feature = "unittests")]
rt::forward!(equal_to<i16> as operator::Call<i16>: call(self, __x: i16, __y: i16) -> bool = Self::call_i16);

impl<T: Copy, U: Copy> operator::Call<pair<T, U>> for equal_to<pair<T, U>>
where
    pair<T, U>: algorithm::Eq<T, U>,
{
    #[inline(always)]
    unsafe fn call(&self, __x: pair<T, U>, __y: pair<T, U>) -> bool {
        equal_to::<pair<T, U>>::call_pair(*self, __x, __y)
    }
}

impl<T: Copy> operator::Call<shared_ptr<T>> for equal_to<shared_ptr<T>> {
    #[inline(always)]
    unsafe fn call(&self, __x: shared_ptr<T>, __y: shared_ptr<T>) -> bool {
        equal_to::<shared_ptr<T>>::call_3::<T, T>(*self, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(equal_to<JSDispatchHandle> as operator::Call<JSDispatchHandle>: call(self, __x: JSDispatchHandle, __y: JSDispatchHandle) -> bool = Self::call_3::<JSDispatchHandleAliasTag, u32>);

impl operator::Call<Ptr<string>> for equal_to<string> {
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<string>, __y: Ptr<string>) -> bool {
        equal_to::<string>::call_string(*self, __x, __y)
    }
}

#[cfg(feature = "redline")]
rt::forward!(equal_to<string_view> as operator::Call<string_view>: call(self, __x: string_view, __y: string_view) -> bool = Self::call_string_view);
#[cfg(feature = "torque_base")]
rt::forward!(equal_to<TypeVector> as operator::Call<Ptr<TypeVector>>: call(self, __x: Ptr<TypeVector>, __y: Ptr<TypeVector>) -> bool = Self::call_type_vector);

impl operator::Call<u8> for equal_to<u8> {
    #[inline(always)]
    unsafe fn call(&self, __x: u8, __y: u8) -> bool { equal_to::<u8>::call_2(*self, __x, __y) }
}

impl operator::Call<u32> for equal_to<u32> {
    #[inline(always)]
    unsafe fn call(&self, __x: u32, __y: u32) -> bool { equal_to::<u32>::call_2(*self, __x, __y) }
}

#[cfg(feature = "unittests")]
rt::forward!(equal_to<u64> as operator::Call<u64>: call(self, __x: u64, __y: u64) -> bool = Self::call_u64);

impl operator::Call<usize> for equal_to<usize> {
    #[inline(always)]
    unsafe fn call(&self, __x: usize, __y: usize) -> bool { equal_to::<usize>::call_usize(*self, __x, __y) }
}

impl operator::Call<u16> for equal_to<u16> {
    #[inline(always)]
    unsafe fn call(&self, __x: u16, __y: u16) -> bool { equal_to::<u16>::call_2(*self, __x, __y) }
}

#[cfg(feature = "shell")]
rt::forward!(equal_to<Global<v8_script::Module>> as operator::Call<Ptr<Global<v8_script::Module>>>: call(self, __x: Ptr<Global<v8_script::Module>>, __y: Ptr<Global<v8_script::Module>>) -> bool = Self::call_module);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ThreadId> as operator::Call<ThreadId>: call(self, __x: ThreadId, __y: ThreadId) -> bool = Self::call_thread_id);
#[cfg(feature = "unittests")]
rt::forward!(equal_to<SnapshotScopeId> as operator::Call<SnapshotScopeId>: call(self, __x: SnapshotScopeId, __y: SnapshotScopeId) -> bool = Self::call_snapshot_scope_id);
#[cfg(feature = "v8")]
rt::forward!(equal_to<BranchHint> as operator::Call<BranchHint>: call(self, __x: BranchHint, __y: BranchHint) -> bool = Self::call_branch_hint);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ConvertReceiverMode> as operator::Call<ConvertReceiverMode>: call(self, __x: ConvertReceiverMode, __y: ConvertReceiverMode) -> bool = Self::call_convert_receiver_mode);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CreateArgumentsType> as operator::Call<CreateArgumentsType>: call(self, __x: CreateArgumentsType, __y: CreateArgumentsType) -> bool = Self::call_create_arguments_type);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ElementsKind> as operator::Call<ElementsKind>: call(self, __x: ElementsKind, __y: ElementsKind) -> bool = Self::call_elements_kind);
#[cfg(feature = "v8")]
rt::forward!(equal_to<Float64> as operator::Call<Float64>: call(self, __x: Float64, __y: Float64) -> bool = Self::call_float64);
#[cfg(feature = "unittests")]
rt::forward!(equal_to<InlineCacheState> as operator::Call<InlineCacheState>: call(self, __x: InlineCacheState, __y: InlineCacheState) -> bool = Self::call_inline_cache_state);
#[cfg(feature = "v8")]
rt::forward!(equal_to<MachineRepresentation> as operator::Call<MachineRepresentation>: call(self, __x: MachineRepresentation, __y: MachineRepresentation) -> bool = Self::call_machine_representation);
#[cfg(feature = "v8")]
rt::forward!(equal_to<MachineType> as operator::Call<MachineType>: call(self, __x: MachineType, __y: MachineType) -> bool = Self::call_machine_type);
#[cfg(feature = "unittests")]
rt::forward!(equal_to<ScriptType> as operator::Call<ScriptType>: call(self, __x: ScriptType, __y: ScriptType) -> bool = Self::call_script_type);
#[cfg(feature = "v8")]
rt::forward!(equal_to<FunctionSig> as operator::Call<Ptr<FunctionSig>>: call(self, __x: Ptr<FunctionSig>, __y: Ptr<FunctionSig>) -> bool = Self::call_function_sig);
#[cfg(feature = "v8")]
rt::forward!(equal_to<SilenceNanMode> as operator::Call<SilenceNanMode>: call(self, __x: SilenceNanMode, __y: SilenceNanMode) -> bool = Self::call_silence_nan_mode);

#[cfg(feature = "v8")]
impl<T: Copy> operator::Call<Tagged<T>> for equal_to<Tagged<T>> {
    #[inline(always)]
    unsafe fn call(&self, __x: Tagged<T>, __y: Tagged<T>) -> bool {
        equal_to::<Tagged<T>>::call_tagged(*self, __x, __y)
    }
}

#[cfg(feature = "v8")]
rt::forward!(equal_to<TaggedHeapObject> as operator::Call<TaggedHeapObject>: call(self, __x: TaggedHeapObject, __y: TaggedHeapObject) -> bool = Self::call_heap_object);
#[cfg(feature = "v8")]
rt::forward!(equal_to<TaggedObject> as operator::Call<TaggedObject>: call(self, __x: TaggedObject, __y: TaggedObject) -> bool = Self::call_object);
#[cfg(feature = "v8")]
rt::forward!(equal_to<WasmCodePointer> as operator::Call<WasmCodePointer>: call(self, __x: WasmCodePointer, __y: WasmCodePointer) -> bool = Self::call_wasm_code_pointer);
#[cfg(feature = "v8")]
rt::forward!(equal_to<BigIntOperationHint> as operator::Call<BigIntOperationHint>: call(self, __x: BigIntOperationHint, __y: BigIntOperationHint) -> bool = Self::call_bigint_operation_hint);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CallForwardVarargsParameters> as operator::Call<CallForwardVarargsParameters>: call(self, __x: CallForwardVarargsParameters, __y: CallForwardVarargsParameters) -> bool = Self::call_call_forward_varargs_parameters);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CallParameters> as operator::Call<Ptr<CallParameters>>: call(self, __x: Ptr<CallParameters>, __y: Ptr<CallParameters>) -> bool = Self::call_call_parameters);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CheckForMinusZeroMode> as operator::Call<CheckForMinusZeroMode>: call(self, __x: CheckForMinusZeroMode, __y: CheckForMinusZeroMode) -> bool = Self::call_check_for_minus_zero_mode);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ConstructForwardVarargsParameters> as operator::Call<ConstructForwardVarargsParameters>: call(self, __x: ConstructForwardVarargsParameters, __y: ConstructForwardVarargsParameters) -> bool = Self::call_construct_forward_varargs_parameters);
#[cfg(feature = "v8")]
rt::forward!(equal_to<DeoptimizeParameters> as operator::Call<Ptr<DeoptimizeParameters>>: call(self, __x: Ptr<DeoptimizeParameters>, __y: Ptr<DeoptimizeParameters>) -> bool = Self::call_deoptimize_parameters);
#[cfg(feature = "v8")]
rt::forward!(equal_to<LoadTrustedPointerParameters> as operator::Call<LoadTrustedPointerParameters>: call(self, __x: LoadTrustedPointerParameters, __y: LoadTrustedPointerParameters) -> bool = Self::call_load_trusted_pointer_parameters);
#[cfg(feature = "v8")]
rt::forward!(equal_to<NumberOperationHint> as operator::Call<NumberOperationHint>: call(self, __x: NumberOperationHint, __y: NumberOperationHint) -> bool = Self::call_number_operation_hint);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ObjectStateInfo> as operator::Call<ObjectStateInfo>: call(self, __x: ObjectStateInfo, __y: ObjectStateInfo) -> bool = Self::call_object_state_info);
#[cfg(feature = "v8")]
rt::forward!(equal_to<RegionObservability> as operator::Call<RegionObservability>: call(self, __x: RegionObservability, __y: RegionObservability) -> bool = Self::call_region_observability);
#[cfg(feature = "v8")]
rt::forward!(equal_to<RpoNumber> as operator::Call<RpoNumber>: call(self, __x: RpoNumber, __y: RpoNumber) -> bool = Self::call_rpo_number);
#[cfg(feature = "v8")]
rt::forward!(equal_to<SharedFunctionInfoRef> as operator::Call<SharedFunctionInfoRef>: call(self, __x: SharedFunctionInfoRef, __y: SharedFunctionInfoRef) -> bool = Self::call_shared_function_info_ref);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ShiftKind> as operator::Call<ShiftKind>: call(self, __x: ShiftKind, __y: ShiftKind) -> bool = Self::call_shift_kind);
#[cfg(feature = "v8")]
rt::forward!(equal_to<S128ImmediateParameter> as operator::Call<Ptr<S128ImmediateParameter>>: call(self, __x: Ptr<S128ImmediateParameter>, __y: Ptr<S128ImmediateParameter>) -> bool = Self::call_s128_immediate_parameter);
#[cfg(feature = "v8")]
rt::forward!(equal_to<StackCheckKind> as operator::Call<StackCheckKind>: call(self, __x: StackCheckKind, __y: StackCheckKind) -> bool = Self::call_stack_check_kind);
#[cfg(feature = "v8")]
rt::forward!(equal_to<StorePairRepresentation> as operator::Call<Ptr<StorePairRepresentation>>: call(self, __x: Ptr<StorePairRepresentation>, __y: Ptr<StorePairRepresentation>) -> bool = Self::call_store_pair_representation);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ToObjectMode> as operator::Call<ToObjectMode>: call(self, __x: ToObjectMode, __y: ToObjectMode) -> bool = Self::call_to_object_mode);
#[cfg(feature = "v8")]
rt::forward!(equal_to<TruncateKind> as operator::Call<TruncateKind>: call(self, __x: TruncateKind, __y: TruncateKind) -> bool = Self::call_truncate_kind);
#[cfg(feature = "v8")]
rt::forward!(equal_to<turbofan_types::Type> as operator::Call<turbofan_types::Type>: call(self, __x: turbofan_types::Type, __y: turbofan_types::Type) -> bool = Self::call_type);
#[cfg(feature = "v8")]
rt::forward!(equal_to<TypedObjectStateInfo> as operator::Call<TypedObjectStateInfo>: call(self, __x: TypedObjectStateInfo, __y: TypedObjectStateInfo) -> bool = Self::call_typed_object_state_info);
#[cfg(feature = "v8")]
rt::forward!(equal_to<BlockIndex> as operator::Call<BlockIndex>: call(self, __x: BlockIndex, __y: BlockIndex) -> bool = Self::call_block_index);
#[cfg(feature = "v8")]
rt::forward!(equal_to<OpIndex> as operator::Call<OpIndex>: call(self, __x: OpIndex, __y: OpIndex) -> bool = Self::call_op_index);

#[cfg(feature = "v8")]
impl<T: Copy> operator::Call<V<T>> for equal_to<V<T>> {
    #[inline(always)]
    unsafe fn call(&self, __x: V<T>, __y: V<T>) -> bool { equal_to::<V<T>>::call_v(*self, __x, __y) }
}

#[cfg(feature = "v8")]
rt::forward!(equal_to<WasmMemoryAddress> as operator::Call<WasmMemoryAddress>: call(self, __x: WasmMemoryAddress, __y: WasmMemoryAddress) -> bool = Self::call_wasm_memory_address);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ObjectField> as operator::Call<ObjectField>: call(self, __x: ObjectField, __y: ObjectField) -> bool = Self::call_object_field);
#[cfg(feature = "v8")]
rt::forward!(equal_to<Bytecode> as operator::Call<Bytecode>: call(self, __x: Bytecode, __y: Bytecode) -> bool = Self::call_bytecode);
#[cfg(feature = "torque_base")]
rt::forward!(equal_to<BuiltinPointerType> as CallBuiltinPointerType<BuiltinPointerType>: call(self, __x: Ptr<BuiltinPointerType>, __y: Ptr<BuiltinPointerType>) -> bool = Self::call_builtin_pointer_type);
#[cfg(feature = "torque_base")]
rt::forward!(equal_to<Item> as operator::Call<Ptr<Item>>: call(self, __x: Ptr<Item>, __y: Ptr<Item>) -> bool = Self::call_item);
#[cfg(feature = "torque_base")]
rt::forward!(equal_to<UnionType> as CallBuiltinPointerType<UnionType>: call(self, __x: Ptr<UnionType>, __y: Ptr<UnionType>) -> bool = Self::call_union_type);
#[cfg(feature = "unittests")]
rt::forward!(equal_to<CanonicalTypeIndex> as operator::Call<CanonicalTypeIndex>: call(self, __x: CanonicalTypeIndex, __y: CanonicalTypeIndex) -> bool = Self::call_canonical_type_index);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ImportWrapperCacheKey> as operator::Call<Ptr<ImportWrapperCacheKey>>: call(self, __x: Ptr<ImportWrapperCacheKey>, __y: Ptr<ImportWrapperCacheKey>) -> bool = Self::call_import_wrapper_cache_key);
#[cfg(feature = "v8")]
rt::forward!(equal_to<StackEntryWrapperCacheKey> as operator::Call<StackEntryWrapperCacheKey>: call(self, __x: StackEntryWrapperCacheKey, __y: StackEntryWrapperCacheKey) -> bool = Self::call_stack_entry_wrapper_cache_key);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CanonicalGroup> as operator::Call<Ptr<CanonicalGroup>>: call(self, __x: Ptr<CanonicalGroup>, __y: Ptr<CanonicalGroup>) -> bool = Self::call_canonical_group);
#[cfg(feature = "v8")]
rt::forward!(equal_to<CanonicalSingletonGroup> as operator::Call<Ptr<CanonicalSingletonGroup>>: call(self, __x: Ptr<CanonicalSingletonGroup>, __y: Ptr<CanonicalSingletonGroup>) -> bool = Self::call_canonical_singleton_group);
#[cfg(feature = "v8")]
rt::forward!(equal_to<ValueType> as operator::Call<ValueType>: call(self, __x: ValueType, __y: ValueType) -> bool = Self::call_value_type);
#[cfg(feature = "v8")]
rt::forward!(equal_to<String16> as operator::Call<Ptr<String16>>: call(self, __x: Ptr<String16>, __y: Ptr<String16>) -> bool = Self::call_string16);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqualToVoid {
    pub _empty: u8,
}

impl EqualToVoid {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call<T: Copy>(self, __t: T, __u: T) -> bool
    where
        T: EqWithLhs,
    {
        <T as EqWithLhs>::eq(__t, __u)
    }

    #[inline]
    pub unsafe fn call_string<T: Copy>(self, __t: Ptr<string>, __u: Ptr<T>) -> bool
    where
        Ptr<string>: EqWithValue<Ptr<T>, i8, CharTraitsI8, allocator<i8>>,
    {
        <Ptr<string> as EqWithValue<Ptr<T>, i8, CharTraitsI8, allocator<i8>>>::eq(__t, __u)
    }

    #[inline]
    pub unsafe fn call_ptr<T: Copy>(self, __t: Ptr<T>, __u: Ptr<T>) -> bool { __t == __u }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_node_t_node<T: Copy>(self, __t: Ptr<Node>, __u: TNode<T>) -> bool { __t == __u.to_node_ptr() }
}

#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<EmbedderStackState, EmbedderStackState, Ptr<EmbedderStackState>, Ptr<EmbedderStackState>>: call(self, __t: EmbedderStackState, __u: EmbedderStackState) -> bool = Self::call_embedder_stack_state);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<f64, f64, Ptr<f64>, Ptr<f64>>: call(self, __t: f64, __u: f64) -> bool = Self::call_f64);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<f32, f32, Ptr<f32>, Ptr<f32>>: call(self, __t: f32, __u: f32) -> bool = Self::call_f32);
#[cfg(feature = "testing")]
rt::forward!(EqualToVoid as gtest_matchers::Call<i32, i32, Ptr<i32>, Ptr<i32>>: call(self, __t: i32, __u: i32) -> bool = Self::call_i32);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<isize, isize, Ptr<isize>, Ptr<isize>>: call(self, __t: isize, __u: isize) -> bool = Self::call_isize);
#[cfg(feature = "v8")]
rt::forward!(EqualToVoid as gtest_matchers::Call<monostate, monostate, Ptr<monostate>, Ptr<monostate>>: call(self, __t: monostate, __u: monostate) -> bool = Self::call::<monostate>);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<ExternalReference, ExternalReference, Ptr<ExternalReference>, Ptr<ExternalReference>>: call(self, __t: ExternalReference, __u: ExternalReference) -> bool = Self::call::<ExternalReference>);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<Ptr<FieldAccess>, Ptr<FieldAccess>, Ptr<FieldAccess>, Ptr<FieldAccess>>: call(self, __t: Ptr<FieldAccess>, __u: Ptr<FieldAccess>) -> bool = Self::call::<Ptr<FieldAccess>>);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<StoreRepresentation, StoreRepresentation, Ptr<StoreRepresentation>, Ptr<StoreRepresentation>>: call(self, __t: StoreRepresentation, __u: StoreRepresentation) -> bool = Self::call::<StoreRepresentation>);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<pair<UseCounterFeature, i32>, pair<UseCounterFeature, i32>, Ptr<pair<UseCounterFeature, i32>>, Ptr<pair<UseCounterFeature, i32>>>: call(self, __t: pair<UseCounterFeature, i32>, __u: pair<UseCounterFeature, i32>) -> bool = Self::call_use_counter_feature);

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy> gtest_matchers::Call<Ptr<string>, Ptr<T>, Ptr<string>, Ptr<U>> for EqualToVoid
where
    Ptr<string>: EqWithValue<Ptr<T>, i8, CharTraitsI8, allocator<i8>>,
{
    #[inline(always)]
    unsafe fn call(&self, __t: Ptr<string>, __u: Ptr<T>) -> bool { EqualToVoid::call_string::<T>(*self, __t, __u) }
}

#[cfg(feature = "testing")]
rt::forward!(EqualToVoid as gtest_matchers::Call<string_view, Ptr<string>, Ptr<string_view>, Ptr<string>>: call(self, __t: string_view, __u: Ptr<string>) -> bool = Self::call_string_view);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<u8, u8, Ptr<u8>, Ptr<u8>>: call(self, __t: u8, __u: u8) -> bool = Self::call_u8);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<u32, u32, Ptr<u32>, Ptr<u32>>: call(self, __t: u32, __u: u32) -> bool = Self::call_u32);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<usize, u32, Ptr<usize>, Ptr<u32>>: call(self, __t: usize, __u: u32) -> bool = Self::call_usize_u32);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<usize, usize, Ptr<usize>, Ptr<usize>>: call(self, __t: usize, __u: usize) -> bool = Self::call_usize_usize);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<u16, u16, Ptr<u16>, Ptr<u16>>: call(self, __t: u16, __u: u16) -> bool = Self::call_u16);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<Ptr<Local<SharedArrayBuffer>>, Ptr<Local<SharedArrayBuffer>>, Ptr<Local<SharedArrayBuffer>>, Ptr<Local<SharedArrayBuffer>>>: call(self, __t: Ptr<Local<SharedArrayBuffer>>, __u: Ptr<Local<SharedArrayBuffer>>) -> bool = Self::call_shared_array_buffer);
#[cfg(feature = "v8")]
rt::forward!(EqualToVoid as gtest_matchers::Call<BinaryOperationHint, BinaryOperationHint, Ptr<BinaryOperationHint>, Ptr<BinaryOperationHint>>: call(self, __t: BinaryOperationHint, __u: BinaryOperationHint) -> bool = Self::call_binary_operation_hint);
#[cfg(feature = "v8")]
rt::forward!(EqualToVoid as gtest_matchers::Call<CompareOperationHint, CompareOperationHint, Ptr<CompareOperationHint>, Ptr<CompareOperationHint>>: call(self, __t: CompareOperationHint, __u: CompareOperationHint) -> bool = Self::call_compare_operation_hint);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<Handle_2<HeapObject>, Handle_2<HeapObject>, Ptr<Handle_2<HeapObject>>, Ptr<Handle_2<HeapObject>>>: call(self, __t: Handle_2<HeapObject>, __u: Handle_2<HeapObject>) -> bool = Self::call_heap_object);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<MachineRepresentation, MachineRepresentation, Ptr<MachineRepresentation>, Ptr<MachineRepresentation>>: call(self, __t: MachineRepresentation, __u: MachineRepresentation) -> bool = Self::call_machine_representation);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<MachineType, MachineType, Ptr<MachineType>, Ptr<MachineType>>: call(self, __t: MachineType, __u: MachineType) -> bool = Self::call_machine_type);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<TryAbortResult, TryAbortResult, Ptr<TryAbortResult>, Ptr<TryAbortResult>>: call(self, __t: TryAbortResult, __u: TryAbortResult) -> bool = Self::call_try_abort_result);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<NumberOperationHint, NumberOperationHint, Ptr<NumberOperationHint>, Ptr<NumberOperationHint>>: call(self, __t: NumberOperationHint, __u: NumberOperationHint) -> bool = Self::call_number_operation_hint);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<Ptr<v8_isolate::Isolate>, Ptr<v8_isolate::Isolate>, Ptr<Ptr<v8_isolate::Isolate>>, Ptr<Ptr<v8_isolate::Isolate>>>: call(self, __t: Ptr<v8_isolate::Isolate>, __u: Ptr<v8_isolate::Isolate>) -> bool = Self::call_ptr::<v8_isolate::Isolate>);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<Ptr<schedule::BasicBlock>, Ptr<schedule::BasicBlock>, Ptr<Ptr<schedule::BasicBlock>>, Ptr<Ptr<schedule::BasicBlock>>>: call(self, __t: Ptr<schedule::BasicBlock>, __u: Ptr<schedule::BasicBlock>) -> bool = Self::call_ptr::<schedule::BasicBlock>);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<Ptr<Node>, Ptr<Node>, Ptr<Ptr<Node>>, Ptr<Ptr<Node>>>: call(self, __t: Ptr<Node>, __u: Ptr<Node>) -> bool = Self::call_ptr::<Node>);
#[cfg(feature = "unittests")]
rt::forward!(EqualToVoid as gtest_matchers::Call<Ptr<Node>, Ptr<Ptr<rt::c_void>>, Ptr<Ptr<Node>>, Ptr<Ptr<rt::c_void>>>: call(self, __t: Ptr<Node>, __u: Ptr<Ptr<rt::c_void>>) -> bool = Self::call_node_ptrrtcvoid);

#[cfg(feature = "unittests")]
impl<T: Copy> gtest_matchers::Call<Ptr<Node>, TNode<T>, Ptr<Ptr<Node>>, Ptr<TNode<T>>> for EqualToVoid {
    #[inline(always)]
    unsafe fn call(&self, __t: Ptr<Node>, __u: TNode<T>) -> bool { EqualToVoid::call_node_t_node::<T>(*self, __t, __u) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct not_equal_to {
    pub _empty: u8,
}

#[cfg(feature = "fuzzers")]
rt::forward!(not_equal_to as variant::Call<i32, Ptr<i32>>: call(self, __t: i32, __u: i32) -> bool = Self::call_i32);
#[cfg(feature = "fuzzers")]
rt::forward!(not_equal_to as variant::Call<Ptr<string>, Ptr<string>>: call(self, __t: Ptr<string>, __u: Ptr<string>) -> bool = Self::call_string);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

impl<_Tp: Copy> less<_Tp> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn assign(&self, other: Self) -> Ptr<Self> { self.p() }
}

impl<T: Copy> less<Ptr<T>> {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<T>, __y: Ptr<T>) -> bool { __x < __y }
}

impl less<i32> {
    #[inline]
    pub unsafe fn call(self, __x: i32, __y: i32) -> bool { __x < __y }
}

#[cfg(feature = "v8")]
rt::forward!(less<u16> as small_map::Call<u16>: call(self, __x: u16, __y: u16) -> bool = Self::call);

impl<T: Copy> small_map::Call<Ptr<T>> for less<Ptr<T>> {
    #[inline(always)]
    unsafe fn call(&self, __x: Ptr<T>, __y: Ptr<T>) -> bool { less::<Ptr<T>>::call(*self, __x, __y) }
}

#[cfg(feature = "v8")]
rt::forward!(less<f64> as small_map::Call<f64>: call(self, __x: f64, __y: f64) -> bool = Self::call);

impl small_map::Call<i32> for less<i32> {
    #[inline(always)]
    unsafe fn call(&self, __x: i32, __y: i32) -> bool { less::<i32>::call(*self, __x, __y) }
}

#[cfg(feature = "redline")]
rt::forward!(less<RarityStateEntry> as CallWithValueRarityStateEntry<RarityStateEntry>: call(self, __x: RarityStateEntry, __y: RarityStateEntry) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(less<string> as small_map::Call<Ptr<string>>: call(self, __x: Ptr<string>, __y: Ptr<string>) -> bool = Self::call_string);
#[cfg(feature = "v8")]
rt::forward!(less<string_view> as small_map::Call<string_view>: call(self, __x: string_view, __y: string_view) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(less<usize> as small_map::Call<usize>: call(self, __x: usize, __y: usize) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(less<CrashKeyId> as small_map::Call<CrashKeyId>: call(self, __x: CrashKeyId, __y: CrashKeyId) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(less<ElementsKind> as small_map::Call<ElementsKind>: call(self, __x: ElementsKind, __y: ElementsKind) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(less<MachineRepresentation> as small_map::Call<MachineRepresentation>: call(self, __x: MachineRepresentation, __y: MachineRepresentation) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(less<OpIndex> as small_map::Call<OpIndex>: call(self, __x: OpIndex, __y: OpIndex) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(less<PropertyKey> as small_map::Call<PropertyKey>: call(self, __x: PropertyKey, __y: PropertyKey) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(less<BigUnit> as CallWithValueRarityStateEntry<BigUnit>: call(self, __x: BigUnit, __y: BigUnit) -> bool = Self::call);
#[cfg(feature = "v8")]
rt::forward!(less<NonblockingPriorityUnit> as CallWithValueRarityStateEntry<NonblockingPriorityUnit>: call(self, __x: NonblockingPriorityUnit, __y: NonblockingPriorityUnit) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(less<ShuffleKey> as small_map::Call<ShuffleKey>: call(self, __x: ShuffleKey, __y: ShuffleKey) -> bool = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LessVoid {
    pub _empty: u8,
}

impl LessVoid {
    #[inline]
    pub unsafe fn call_2<T: Copy>(self, __t: Ptr<T>, __u: Ptr<T>) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call<T: Copy>(self, __t: T, __u: T) -> bool
    where
        T: Lt,
    {
        <T as Lt>::lt(__t, __u)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn call_segmented_table_segment<T: Copy, const N: usize>(
        self,
        __t: SegmentedTableSegment<T, N>,
        __u: SegmentedTableSegment<T, N>,
    ) -> bool {
        __t.lt(__u.base)
    }
}

pub trait Lt: Sized {
    unsafe fn lt(a: Self, b: Self) -> bool;
}

impl<T: Copy> utility::CallWithValue<Ptr<T>, Ptr<Ptr<T>>> for LessVoid {
    #[inline(always)]
    unsafe fn call(&self, __t: Ptr<T>, __u: Ptr<T>) -> bool { LessVoid::call_2::<T>(*self, __t, __u) }
}

#[cfg(feature = "torque_base")]
rt::forward!(LessVoid as utility::CallWithValue<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Ptr<Option<unsafe fn(*mut Ptr<i8>) -> bool>>>: call(self, __t: Option<unsafe fn(*mut Ptr<i8>) -> bool>, __u: Option<unsafe fn(*mut Ptr<i8>) -> bool>) -> bool = Self::call_fn);
#[cfg(feature = "unittests")]
rt::forward!(LessVoid as utility::CallWithValue<UseCounterFeature, Ptr<UseCounterFeature>>: call(self, __t: UseCounterFeature, __u: UseCounterFeature) -> bool = Self::call_use_counter_feature);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as utility::CallWithValue<Builtin, Ptr<Builtin>>: call(self, __t: Builtin, __u: Builtin) -> bool = Self::call::<Builtin>);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as utility::CallWithValue<RootIndex, Ptr<RootIndex>>: call(self, __t: RootIndex, __u: RootIndex) -> bool = Self::call::<RootIndex>);
#[cfg(feature = "torque_base")]
rt::forward!(LessVoid as utility::CallWithValue<Ptr<CppInclude>, Ptr<CppInclude>>: call(self, __t: Ptr<CppInclude>, __u: Ptr<CppInclude>) -> bool = Self::call::<Ptr<CppInclude>>);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as utility::CallWithValue<ElementsKind, Ptr<ElementsKind>>: call(self, __t: ElementsKind, __u: ElementsKind) -> bool = Self::call_elements_kind);
#[cfg(feature = "unittests")]
rt::forward!(LessVoid as utility::CallWithValue<MachineRepresentation, Ptr<MachineRepresentation>>: call(self, __t: MachineRepresentation, __u: MachineRepresentation) -> bool = Self::call_machine_representation);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> utility::CallWithValue<SegmentedTableSegment<T, N>, Ptr<SegmentedTableSegment<T, N>>>
    for LessVoid
{
    #[inline(always)]
    unsafe fn call(&self, __t: SegmentedTableSegment<T, N>, __u: SegmentedTableSegment<T, N>) -> bool {
        LessVoid::call_segmented_table_segment::<T, N>(*self, __t, __u)
    }
}

#[cfg(feature = "v8")]
rt::forward!(LessVoid as utility::CallWithValue<Tagged<AccessorPair>, Ptr<Tagged<AccessorPair>>>: call(self, __t: Tagged<AccessorPair>, __u: Tagged<AccessorPair>) -> bool = Self::call_accessor_pair);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as utility::CallWithValue<TaggedSmi, Ptr<TaggedSmi>>: call(self, __t: TaggedSmi, __u: TaggedSmi) -> bool = Self::call_smi);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithValueMoveKey<MoveKey, Ptr<MoveKey>>: call(self, __t: Ptr<MoveKey>, __u: Ptr<MoveKey>) -> bool = Self::call_move_key);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as utility::CallWithValue<HeapObjectRef, Ptr<HeapObjectRef>>: call(self, __t: HeapObjectRef, __u: HeapObjectRef) -> bool = Self::call_heap_object_ref);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as utility::CallWithValue<MapRef, Ptr<MapRef>>: call(self, __t: MapRef, __u: MapRef) -> bool = Self::call_map_ref);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as utility::CallWithValue<RpoNumber, Ptr<RpoNumber>>: call(self, __t: RpoNumber, __u: RpoNumber) -> bool = Self::call_rpo_number);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as utility::CallWithValue<Variable, Ptr<Variable>>: call(self, __t: Variable, __u: Variable) -> bool = Self::call_variable);
#[cfg(feature = "unittests")]
rt::forward!(LessVoid as utility::CallWithValue<InterpreterStateKey, Ptr<InterpreterStateKey>>: call(self, __t: InterpreterStateKey, __u: InterpreterStateKey) -> bool = Self::call_interpreter_state_key);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as utility::CallWithValue<OpIndex, Ptr<OpIndex>>: call(self, __t: OpIndex, __u: OpIndex) -> bool = Self::call_op_index);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as utility::CallWithValue<PropertyKey, Ptr<PropertyKey>>: call(self, __t: PropertyKey, __u: PropertyKey) -> bool = Self::call_property_key);
#[cfg(feature = "torque_base")]
rt::forward!(LessVoid as utility::CallWithValue<Ptr<DefinitionLocation>, Ptr<DefinitionLocation>>: call(self, __t: Ptr<DefinitionLocation>, __u: Ptr<DefinitionLocation>) -> bool = Self::call_definition_location);
#[cfg(feature = "torque_base")]
rt::forward!(LessVoid as utility::CallWithValue<SourceId, Ptr<SourceId>>: call(self, __t: SourceId, __u: SourceId) -> bool = Self::call_source_id);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithValueMoveKey<NativeModuleCacheKey, Ptr<NativeModuleCacheKey>>: call(self, __t: Ptr<NativeModuleCacheKey>, __u: Ptr<NativeModuleCacheKey>) -> bool = Self::call_native_module_cache_key);
#[cfg(feature = "testing")]
rt::forward!(LessVoid as utility::CallWithValue<WasmOpcode, Ptr<WasmOpcode>>: call(self, __t: WasmOpcode, __u: WasmOpcode) -> bool = Self::call_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(LessVoid as utility::CallWithValue<ShuffleKey, Ptr<ShuffleKey>>: call(self, __t: ShuffleKey, __u: ShuffleKey) -> bool = Self::call_shuffle_key);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as CallWithValueMoveKey<String16, Ptr<String16>>: call(self, __t: Ptr<String16>, __u: Ptr<String16>) -> bool = Self::call_string16);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct greater<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __perfect_forward_impl<_BoundArgs1> {
    pub __bound_args: TupleMember<_BoundArgs1>,
}

impl<T: Copy> __perfect_forward_impl<Ptr<T>> {
    #[inline]
    pub unsafe fn new(__bound_args: Ptr<rt::MemberFn>, __bound_args_2: Ptr<T>) -> Self {
        Self { __bound_args: TupleMember::new(__bound_args, __bound_args_2) }
    }
}

#[cfg(feature = "v8")]
impl __perfect_forward_impl<Ptr<CanonicalEquality>> {
    #[inline]
    pub unsafe fn call_with_2_args<T: Copy, U: Copy>(&self, __args: T, __args_2: T) -> bool
    where
        Ptr<rt::MemberFn>:
            InvokeAnalyzeClosure<Ptr<CanonicalEquality>, T, T, bool, Ptr<Ptr<CanonicalEquality>>, Ptr<U>, Ptr<U>>,
    {
        rt::zeroed!(__bind_front_op).call::<_, U>(
            get_mut_ptr_0_member(self.__bound_args.p()),
            *get_mut_ptr_1_member(self.__bound_args.p()),
            __args,
            __args_2,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangesEqualTo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RangesLess {
    pub _empty: u8,
}

impl RangesLess {
    #[inline]
    pub unsafe fn call(self, __t: i32, __u: i32) -> bool { __t < __u }
}

impl<T: Copy, U: Copy> CallWithI32AndValue<i32, T, U> for RangesLess {
    #[inline(always)]
    unsafe fn call(&self, __t: i32, __u: i32) -> bool { RangesLess::call(*self, __t, __u) }
}

#[cfg(feature = "v8")]
rt::forward!(RangesLess as CallWithI32AndValue<isize, Ptr<isize>, Ptr<isize>>: call(self, __t: isize, __u: isize) -> bool = Self::call_isize);

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/functional.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
