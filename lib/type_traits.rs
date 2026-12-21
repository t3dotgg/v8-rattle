//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/integral_constant.h, third_party/libc++/src/include/__type_traits/invoke.h, third_party/libc++/src/include/__type_traits/is_same.h, third_party/libc++/src/include/__type_traits/make_transparent.h, third_party/libc++/src/include/__type_traits/make_unsigned.h, third_party/libc++/src/include/__type_traits/type_list.h

use crate::lib::{algorithm, functional};
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::algorithm::{
    CallWithLhs, FindGenericClosure, InvokeAddNegatedPowersClosure, InvokeAllOfClosure,
    InvokeCompactMicrotaskQueuesClosure, InvokeEqualTo, InvokeFindGenericClosure, InvokeFlushNodesToBlockClosure,
    InvokeGetArgumentValuesAsTupleClosure, InvokeHashEqHash, InvokeLocalClosure, InvokeNewInstanceClosure,
    InvokeOnAddedClosure, InvokePopContextClosure, InvokeReleaseUpToClosure, InvokeTargetFlagEntry, InvokeU32,
    InvokeU8, LessVoid, __equal_to,
};
use crate::lib::array::array;
use crate::lib::functional::{
    InvokeAnalyzeClosure, InvokeExecuteMainThreadWhileParkedClosure, InvokeGetBufferSizeAndAlignmentForClosure,
    InvokeHandleReplacementFieldClosure, RangesLess, __bind_front_t, __identity, function, identity, less, plus,
};
use crate::lib::map::__map_value_compare;
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::{__optional_destruct_base, __optional_move_base, optional, optional_2, optional_3};
use crate::lib::ostream::ostream;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::tuple::{
    InvokeForEachOperandClosure, InvokeForEachOperandClosureWith5Args, InvokeForEachOperandClosureWith6Args,
    InvokeForEachOperandClosureWithArgs, InvokeI32, InvokeI8, InvokeIncClosure, InvokeRawMatchClosure,
    InvokeRawMatchClosureWith2Args, InvokeRawMatchClosureWith5Args, InvokeRawMatchClosureWith6Args,
    InvokeRawMatchClosureWithArgs, InvokeResolveAllClosure, MakeFromTupleClosure, TupleI16I32Str, TupleI16I32U16,
    TupleI16Str, TupleI16U16U32, TupleI16U32, TupleI16U32U32, TupleI32, TupleU32, TupleV, TupleVV, tuple, tuple_0,
    tuple_1_4, tuple_2, tuple_4, tuple_7,
};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::iterator;
use crate::src::base::iterator::{DerefClosure, IncClosure};
use crate::src::base::once::CallOnceClosure;
use crate::src::base::small_vector::{New, SmallVector};
use crate::src::base::string_format::{FormattedStringPart, FormattedStringPartI8};
use crate::src::common::globals::VariableMode;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{CallWithSeed, HashKey};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::StdFunctionAdaptor;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::AddNegatedPowersClosure;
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
    ConstructNewResultFromMatchInfoClosure, FlatSubject, RegExpBuiltinsAssemblerRegExpInitializeClosure,
    RegExpBuiltinsAssemblerRegExpInitializeClosure_2, RegExpBuiltinsAssemblerRegExpInitializeClosure_3,
    RegExpBuiltinsAssemblerRegExpInitializeClosure_4, RegExpMatchGlobalClosure, ReplaceMatchesClosure,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::builtins_string_gen::{
    AllocAndCopyStringCharactersClosure, AllocateConsStringClosure, AllocateConsStringClosure_2,
    CopyStringCharactersClosure, GenerateStringPrototypeMatchAllImplClosure, GenerateStringPrototypeReplaceImplClosure,
    GenerateStringPrototypeSplitImplClosure, StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure,
    StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2,
};
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::lib::type_traits::{
    __invoke_add_constructor_entries_from_fast_js_array_closure,
    __invoke_add_constructor_entries_from_fast_js_array_closure_2, __invoke_add_constructor_entries_from_set_closure,
    __invoke_allocate_cons_string_closure, __invoke_allocate_cons_string_closure_2,
    __invoke_binary_op_with_feedback_without_dispatch_closure, __invoke_build_append_js_array_closure,
    __invoke_call_iterator_next_closure, __invoke_call_js_with_spread_and_dispatch_closure, __invoke_check_closure,
    __invoke_clone_elements_of_fixed_array_closure, __invoke_construct_new_result_from_match_info_closure,
    __invoke_copy_range_closure, __invoke_copy_range_closure_2, __invoke_copy_to_fixed_array_with_holes_closure,
    __invoke_exit_point_closure, __invoke_find_key_index_for_insertion_closure,
    __invoke_find_key_index_for_key_closure, __invoke_for_of_next_helper_closure,
    __invoke_generate_add_lhs_is_string_constant_internalize_baseline_impl_closure,
    __invoke_generate_add_lhs_is_string_constant_internalize_trampoline_impl_closure,
    __invoke_generate_add_lhs_is_string_constant_internalize_with_feedback_impl_closure,
    __invoke_generate_add_rhs_is_string_constant_internalize_baseline_impl_closure,
    __invoke_generate_add_rhs_is_string_constant_internalize_trampoline_impl_closure,
    __invoke_generate_add_rhs_is_string_constant_internalize_with_feedback_impl_closure,
    __invoke_generate_array_prototype_push_impl_closure,
    __invoke_generate_async_from_sync_iterator_method_closure_generate_async_from_sync_iterator_method_closure,
    __invoke_generate_async_from_sync_iterator_method_closure_generate_async_from_sync_iterator_method_closure_2,
    __invoke_generate_async_from_sync_iterator_method_closure_js_receiver,
    __invoke_generate_async_from_sync_iterator_prototype_next_impl_closure,
    __invoke_generate_async_from_sync_iterator_prototype_return_impl_closure,
    __invoke_generate_async_from_sync_iterator_prototype_throw_impl_closure,
    __invoke_generate_async_generator_return_impl_closure, __invoke_generate_binary_op_and_try_patch_code_closure,
    __invoke_generate_clone_object_ic_slow_closure, __invoke_generate_construct_baseline_impl_closure,
    __invoke_generate_construct_forward_all_args_baseline_impl_closure,
    __invoke_generate_construct_forward_all_args_with_feedback_impl_closure,
    __invoke_generate_construct_with_feedback_impl_closure,
    __invoke_generate_construct_with_spread_baseline_impl_closure,
    __invoke_generate_construct_with_spread_with_feedback_impl_closure,
    __invoke_generate_create_object_from_slow_boilerplate_helper_impl_closure,
    __invoke_generate_divide_with_feedback_closure_float64_t, __invoke_generate_divide_with_feedback_closure_smi,
    __invoke_generate_exponentiate_with_feedback_closure_float64_t,
    __invoke_generate_exponentiate_with_feedback_closure_smi, __invoke_generate_get_property_impl_closure_int_ptr_t,
    __invoke_generate_get_property_impl_closure_name,
    __invoke_generate_get_property_with_receiver_impl_closure_int_ptr_t,
    __invoke_generate_get_property_with_receiver_impl_closure_name, __invoke_generate_impl_closure,
    __invoke_generate_modulus_with_feedback_closure_float64_t, __invoke_generate_modulus_with_feedback_closure_smi,
    __invoke_generate_multiply_with_feedback_closure_float64_t, __invoke_generate_multiply_with_feedback_closure_smi,
    __invoke_generate_object_assign_impl_closure, __invoke_generate_object_to_string_impl_closure,
    __invoke_generate_object_to_string_impl_closure_2, __invoke_generate_object_to_string_impl_closure_3,
    __invoke_generate_string_from_char_code_impl_closure, __invoke_generate_string_from_char_code_impl_closure_2,
    __invoke_generate_string_prototype_match_all_impl_closure, __invoke_generate_string_prototype_replace_impl_closure,
    __invoke_generate_string_prototype_split_impl_closure, __invoke_generate_string_to_lower_case_intl_impl_closure,
    __invoke_generate_subtract_with_feedback_closure_float64_t, __invoke_generate_subtract_with_feedback_closure_smi,
    __invoke_generate_unary_op_and_try_patch_code_closure,
    __invoke_generate_wasm_string_to_lower_case_intl_impl_closure, __invoke_generate_weak_collection_set_impl_closure,
    __invoke_generate_weak_map_prototype_get_or_insert_impl_closure,
    __invoke_get_function_context_slot_initial_value_closure_2, __invoke_get_result_value_for_hole_closure,
    __invoke_handle_load_field_closure, __invoke_handle_store_field_and_return_closure,
    __invoke_handle_store_ic_proto_handler_closure, __invoke_has_property_closure_int_ptr_t,
    __invoke_has_property_closure_name, __invoke_is_prototype_typed_array_prototype_closure,
    __invoke_lazy_load_ic_parameters_closure, __invoke_lazy_load_ic_parameters_closure_2,
    __invoke_lazy_load_ic_parameters_closure_3, __invoke_load_and_normalize_fixed_array_element_closure,
    __invoke_load_fast_properties_closure_2, __invoke_load_ic_field_closure, __invoke_load_map_back_pointer_closure,
    __invoke_load_map_back_pointer_closure_2, __invoke_make_vector_slot_feedback_updater_closure,
    __invoke_move_elements_closure, __invoke_regexp_initialize_closure, __invoke_regexp_initialize_closure_2,
    __invoke_regexp_initialize_closure_3, __invoke_regexp_initialize_closure_4, __invoke_regexp_match_global_closure,
    __invoke_replace_matches_closure, __invoke_run_promise_hook_closure, __invoke_set_or_copy_data_properties_closure,
    __invoke_set_or_copy_data_properties_closure_2, __invoke_setup_builtins_internal_closure,
    __invoke_store_ic_frequent_handler_closure, __invoke_tagged_to_word32_or_bigint_impl_closure,
    __invoke_to_length_inline_closure, __invoke_to_length_inline_closure_2, __invoke_to_number_inline_closure,
    __invoke_to_number_inline_closure_2,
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
    CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2, CodeStubAssemblerHasPropertyClosure,
    CodeStubAssemblerHasPropertyClosure_2, CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2,
    CodeStubAssemblerLoadFastPropertiesClosure_2, CodeStubAssemblerLoadMapBackPointerClosure_2,
    CodeStubAssemblerToLengthInlineClosure, CodeStubAssemblerToLengthInlineClosure_2,
    CodeStubAssemblerToNumberInlineClosure, CodeStubAssemblerToNumberInlineClosure_2, CopyToFixedArrayWithHolesClosure,
    ExtractToFixedArrayClosure, FastCloneJSObjectClosure, ForOfNextHelperClosure,
    GenerateBinaryOpAndTryPatchCodeClosure, GenerateUnaryOpAndTryPatchCodeClosure, GetResultValueForHoleClosure,
    LookupLinearClosure, MoveElementsClosure,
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
    UnaryOpAssemblerImplIncrementOrDecrementClosure, UnaryOpAssemblerImplIncrementOrDecrementClosure_2,
    UnaryOpAssemblerImplIncrementOrDecrementClosure_3,
};
#[cfg(feature = "builtins")]
use crate::src::interpreter::interpreter_assembler::CallJSWithSpreadAndDispatchClosure;
#[cfg(feature = "builtins")]
use crate::src::interpreter::interpreter_generator::{BinaryOpWithFeedbackWithoutDispatchClosure, GenerateImplClosure};
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::lib::type_traits::{
    __invoke_call_function_with_stack_pointer_checks_closure, __invoke_process_symbol_closure,
    __invoke_test_allocate_name_dictionary_closure, __invoke_test_allocate_ordered_hash_map_closure,
    __invoke_test_allocate_ordered_hash_set_closure, __invoke_test_allocate_ordered_name_dictionary_closure,
    __invoke_test_arguments_for_each_closure, __invoke_test_fast_api_calls_string_closure_4,
    __invoke_test_fast_api_calls_string_closure_5, __invoke_test_fast_api_calls_string_closure_6,
    __invoke_test_fast_api_calls_string_closure_7,
};
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::test_code_stub_assembler::CallFunctionWithStackPointerChecksClosure;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_code_stub_assembler::TestArgumentsForEachClosure;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_disasm_regex_helper::{ProcessSymbolClosure, SymbolVectorElem};
#[cfg(feature = "fuzzers")]
use crate::test_::fuzzer::wasm::deopt::PrintI32Closure;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::minimize_command::{RunClosure, RunClosure_2, RunClosure_3, RunClosure_4};
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::roundtrip_command::HarnessRunClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::selftest_command::RunSelftestClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::selftest_selection::UngeneratedKind;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::shell_command::{
    ShellReduceClosure, ShellReduceClosure_2, ShellReduceClosure_3, ShellReduceClosure_4,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::type_traits;
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::type_traits::{
    __invoke_fuzz_one_closure, __invoke_initialize_process_once_closure, __invoke_launch_closure,
    __invoke_pick_generator_closure, __invoke_process_crash_closure, __invoke_reduce_closure,
    __invoke_reduce_closure_2, __invoke_reduce_closure_3, __invoke_reduce_closure_4, __invoke_run_closure_ref,
    __invoke_run_closure_ref_2, __invoke_run_closure_ref_3, __invoke_run_closure_ref_4, __invoke_run_selftest_closure,
    __invoke_scopes_closure, __invoke_start_closure, __invoke_ungenerated_kind,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::BuilderSlot;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::program::ScopesClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::PickRelatedClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::OnAddedClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::engine::fuzzer::{FuzzOneClosure, LaunchClosure, ProcessCrashClosure, StartClosure};
#[cfg(feature = "redline")]
use crate::experimental::redline::exec::reprl::InitializeProcessOnceClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::generator::Generator;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::explore::ExploreMutatorMutateClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::mutators::PickGeneratorClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::probing::ProbingMutatorMutateClosure;
#[cfg(feature = "testing")]
use crate::test_::common::copies::lib::type_traits::{
    __invoke_connect_session_closure, __invoke_create_context_closure, __invoke_test_property_key_is,
};
#[cfg(feature = "testing")]
use crate::test_::inspector::inspector_test::{ConnectSessionClosure, CreateContextClosure};
#[cfg(feature = "testing")]
use crate::test_::inspector::isolate_data::InspectorIsolateData;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ActionAdaptor;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::TestSuiteRunClosure;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest_internal::TestPropertyKeyIs;
#[cfg(feature = "tests")]
use crate::test_::common::code_assembler_tester::{
    CodeAssemblerTesterClosure, CodeAssemblerTesterClosure_2, CodeAssemblerTesterClosure_3,
    CodeAssemblerTesterClosure_4, CodeAssemblerTesterClosure_5, CodeAssemblerTesterClosure_6,
};
#[cfg(feature = "tests")]
use crate::test_::shared::copies::lib::format::{HandleReplacementFieldClosure, SubstituteArgIdClosure};
#[cfg(feature = "tests")]
use crate::test_::shared::copies::lib::type_traits::{__invoke_builtin, __invoke_builtin_2, __invoke_zone, __invoke_zone_2};
#[cfg(feature = "tests")]
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::ArbitraryFloat32Closure_2;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::OptimizeCfgClosure;
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::lib::type_traits::{
    __invoke_generate_exported_macros_assembler_closure_generate_exported_macros_assembler_closure,
    __invoke_generate_exported_macros_assembler_closure_usize, __invoke_generate_macro_function_declaration_closure,
    __invoke_lookup_callable_closure, __invoke_lookup_callable_closure_2, __invoke_name_overloads_closure_2,
    __invoke_optimize_cfg_closure, __invoke_report_all_unused_macros_closure,
    __invoke_write_field_offset_getter_closure,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::ExternMacro;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{
    GenerateMacroFunctionDeclarationClosure, ImplementationVisitorGenerateExportedMacrosAssemblerClosure,
    ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2, LookupCallableClosureDeclarable,
    LookupCallableClosureMethod, ReportAllUnusedMacrosClosure, WriteFieldOffsetGetterClosure,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json::JsonValue;
#[cfg(feature = "torque_base")]
use crate::src::torque::rust_generator::{NameOverloadsClosure, NameOverloadsClosure_3, NameOverloadsClosure_4};
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{OpKind, ThenSettleKind};
#[cfg(feature = "unittests")]
use crate::lib::absl::base::fast_type_id::FastTypeIdType;
#[cfg(feature = "unittests")]
use crate::lib::absl::functional::any_invocable::AnyInvocable_2;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::distributions::UniformUpperBound;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::internal::uniform_helper;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::internal::uniform_helper::{IntervalClosedOpenTag, UniformDistributionWrapper};
#[cfg(feature = "unittests")]
use crate::lib::optional::OptionalStringTupleI8;
#[cfg(feature = "unittests")]
use crate::lib::tuple::TupleElementOfImplCorpusTypeVariantList;
#[cfg(feature = "unittests")]
use crate::lib::variant::GenericAssignClosure;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::operations::{A0, A11F8, B0, B0100, C1, D0100};
#[cfg(feature = "unittests")]
use crate::test_::unittests::api::api_wasm_unittest::{
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3,
    ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4,
    WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::api::gc_callbacks_unittest::{
    GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure,
    GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2,
};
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
use crate::test_::unittests::compiler::turboshaft::opmask_unittest::{
    IsSameV, IsSameV_10, IsSameV_2, IsSameV_3, IsSameV_4, IsSameV_5, IsSameV_6, IsSameV_7, IsSameV_8, IsSameV_9,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::algorithm::GenerateClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{TupleF64, TupleStringBasicStringI8};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::type_traits::{
    IS_SAME_V_A0_A0_STATIC, IS_SAME_V_A0_A11F8_STATIC, IS_SAME_V_A0_B0100_STATIC, IS_SAME_V_A0_B0_STATIC,
    IS_SAME_V_A0_C1_STATIC, IS_SAME_V_A0_D0100_STATIC, IS_SAME_V_A0_VOID_STATIC, IS_SAME_V_A11F8_A0_STATIC,
    IS_SAME_V_A11F8_A11F8_STATIC, IS_SAME_V_A11F8_B0100_STATIC, IS_SAME_V_A11F8_B0_STATIC, IS_SAME_V_A11F8_C1_STATIC,
    IS_SAME_V_A11F8_D0100_STATIC, IS_SAME_V_A11_F8_VOID_STATIC, IS_SAME_V_A1_A0_STATIC, IS_SAME_V_A1_A11F8_STATIC,
    IS_SAME_V_A1_B0100_STATIC, IS_SAME_V_A1_B0_STATIC, IS_SAME_V_A1_C1_STATIC, IS_SAME_V_A1_D0100_STATIC,
    IS_SAME_V_A1_VOID_STATIC, IS_SAME_V_B0100_A0_STATIC, IS_SAME_V_B0100_A11F8_STATIC, IS_SAME_V_B0100_B0100_STATIC,
    IS_SAME_V_B0100_B0_STATIC, IS_SAME_V_B0100_C1_STATIC, IS_SAME_V_B0100_D0100_STATIC, IS_SAME_V_B0100_VOID_STATIC,
    IS_SAME_V_B0_A0_STATIC, IS_SAME_V_B0_A11F8_STATIC, IS_SAME_V_B0_B0100_STATIC, IS_SAME_V_B0_B0_STATIC,
    IS_SAME_V_B0_C1_STATIC, IS_SAME_V_B0_D0100_STATIC, IS_SAME_V_B0_VOID_STATIC, IS_SAME_V_B11F8_A0_STATIC,
    IS_SAME_V_B11F8_A11F8_STATIC, IS_SAME_V_B11F8_B0100_STATIC, IS_SAME_V_B11F8_B0_STATIC, IS_SAME_V_B11F8_C1_STATIC,
    IS_SAME_V_B11F8_D0100_STATIC, IS_SAME_V_B11_F8_VOID_STATIC, IS_SAME_V_C0_A0_STATIC, IS_SAME_V_C0_A11F8_STATIC,
    IS_SAME_V_C0_B0100_STATIC, IS_SAME_V_C0_B0_STATIC, IS_SAME_V_C0_C1_STATIC, IS_SAME_V_C0_D0100_STATIC,
    IS_SAME_V_C0_VOID_STATIC, IS_SAME_V_C1_A0_STATIC, IS_SAME_V_C1_A11F8_STATIC, IS_SAME_V_C1_B0100_STATIC,
    IS_SAME_V_C1_B0_STATIC, IS_SAME_V_C1_C1_STATIC, IS_SAME_V_C1_D0100_STATIC, IS_SAME_V_C1_VOID_STATIC,
    IS_SAME_V_D0100_A0_STATIC, IS_SAME_V_D0100_A11F8_STATIC, IS_SAME_V_D0100_B0100_STATIC, IS_SAME_V_D0100_B0_STATIC,
    IS_SAME_V_D0100_C1_STATIC, IS_SAME_V_D0100_D0100_STATIC, IS_SAME_V_D0100_VOID_STATIC, IS_SAME_V_D0_A0_STATIC,
    IS_SAME_V_D0_A11F8_STATIC, IS_SAME_V_D0_B0100_STATIC, IS_SAME_V_D0_B0_STATIC, IS_SAME_V_D0_C1_STATIC,
    IS_SAME_V_D0_D0100_STATIC, IS_SAME_V_D0_VOID_STATIC, __invoke_action_adaptor, __invoke_action_adaptor_2,
    __invoke_arbitrary_flags_closure, __invoke_arbitrary_float32_closure, __invoke_arbitrary_simd_closure,
    __invoke_code_assembler_tester_closure_builtin, __invoke_code_assembler_tester_closure_zone,
    __invoke_fn_any_invocable, __invoke_generate_closure, __invoke_handle_crash_closure, __invoke_i32,
    __invoke_impl_bernoulli, __invoke_init_closure_function_type, __invoke_init_closure_then_settle_kind,
    __invoke_init_closure_u8_in_range_impl, __invoke_invoke_mock_closure, __invoke_js_equal_closure,
    __invoke_list_registered_tests_closure, __invoke_location_operand, __invoke_logical_any_closure,
    __invoke_logical_any_closure_2, __invoke_logical_any_closure_3, __invoke_member_bind_front_t_ref,
    __invoke_minimize_corpus_if_in_minimization_mode_closure, __invoke_next_state_closure,
    __invoke_operator_change_closure_observable_node_state, __invoke_operator_change_closure_operator_change_closure,
    __invoke_populate_from_seeds_closure, __invoke_read_reproducer_to_minimize_closure,
    __invoke_register_fuzz_tests_as_google_tests_closure, __invoke_run_in_fuzzing_mode_closure,
    __invoke_run_in_unit_test_mode_closure, __invoke_run_one_input_closure, __invoke_run_specified_fuzz_test_closure,
    __invoke_run_stream_test_more_functions_can_be_serialized_callback_closure,
    __invoke_run_stream_test_more_functions_can_be_serialized_callback_with_timeout_closure,
    __invoke_run_wasm_i32_div_u_on_different_registers_closure,
    __invoke_run_wasm_i32_rem_u_on_different_registers_closure,
    __invoke_run_wasm_i32_shr_u_on_different_registers_closure,
    __invoke_run_wasm_i64_div_u_on_different_registers_closure,
    __invoke_run_wasm_i64_rem_u_on_different_registers_closure,
    __invoke_run_wasm_i64_shr_u_on_different_registers_closure, __invoke_runtime_closure,
    __invoke_speculative_number_equal_closure, __invoke_test_body_closure, __invoke_test_body_closure_2,
    __invoke_test_body_closure_3, __invoke_test_body_closure_4, __invoke_test_body_closure_5,
    __invoke_test_body_closure_6, __invoke_test_body_closure_ref, __invoke_test_body_closure_ref_10,
    __invoke_test_body_closure_ref_11, __invoke_test_body_closure_ref_12, __invoke_test_body_closure_ref_13,
    __invoke_test_body_closure_ref_14, __invoke_test_body_closure_ref_15, __invoke_test_body_closure_ref_16,
    __invoke_test_body_closure_ref_17, __invoke_test_body_closure_ref_18, __invoke_test_body_closure_ref_19,
    __invoke_test_body_closure_ref_2, __invoke_test_body_closure_ref_20, __invoke_test_body_closure_ref_21,
    __invoke_test_body_closure_ref_22, __invoke_test_body_closure_ref_23, __invoke_test_body_closure_ref_24,
    __invoke_test_body_closure_ref_25, __invoke_test_body_closure_ref_26, __invoke_test_body_closure_ref_27,
    __invoke_test_body_closure_ref_28, __invoke_test_body_closure_ref_29, __invoke_test_body_closure_ref_3,
    __invoke_test_body_closure_ref_30, __invoke_test_body_closure_ref_31, __invoke_test_body_closure_ref_32,
    __invoke_test_body_closure_ref_33, __invoke_test_body_closure_ref_34, __invoke_test_body_closure_ref_35,
    __invoke_test_body_closure_ref_36, __invoke_test_body_closure_ref_37, __invoke_test_body_closure_ref_4,
    __invoke_test_body_closure_ref_5, __invoke_test_body_closure_ref_6, __invoke_test_body_closure_ref_7,
    __invoke_test_body_closure_ref_8, __invoke_test_body_closure_ref_9,
    __invoke_test_body_closure_ref_gc_callback_flags, __invoke_test_body_closure_ref_gc_callback_flags_2,
    __invoke_test_body_closure_ref_graph, __invoke_test_body_closure_ref_isolate,
    __invoke_test_body_closure_ref_isolate_2, __invoke_test_body_closure_ref_isolate_3,
    __invoke_test_body_closure_ref_isolate_4, __invoke_test_body_closure_ref_isolate_5,
    __invoke_test_body_closure_ref_json_value, __invoke_test_body_closure_ref_json_value_2,
    __invoke_test_body_closure_ref_json_value_3, __invoke_test_body_closure_ref_json_value_4,
    __invoke_test_body_closure_ref_json_value_5, __invoke_test_body_closure_ref_json_value_6,
    __invoke_test_body_closure_ref_json_value_7, __invoke_test_body_closure_ref_json_value_8,
    __invoke_test_body_closure_ref_json_value_9, __invoke_test_body_closure_ref_new_isolate_scope,
    __invoke_test_body_closure_ref_new_isolate_scope_2, __invoke_test_body_closure_ref_new_isolate_scope_3,
    __invoke_test_body_closure_ref_new_isolate_scope_4, __invoke_test_body_closure_ref_test_body_closure,
    __invoke_test_body_closure_ref_test_body_closure_2, __invoke_test_body_closure_ref_test_body_closure_3,
    __invoke_test_body_closure_ref_test_body_closure_4, __invoke_test_body_closure_ref_test_body_closure_5,
    __invoke_test_body_closure_ref_test_body_closure_6, __invoke_test_body_closure_ref_test_body_closure_7,
    __invoke_test_body_closure_ref_test_body_closure_8, __invoke_test_body_closure_ref_usize,
    __invoke_test_body_closure_ref_usize_2, __invoke_test_body_closure_std_function_adaptor,
    __invoke_test_module_sharing_between_isolates_closure, __invoke_to_corpus_closure_bool,
    __invoke_to_corpus_closure_i32, __invoke_to_corpus_closure_string, __invoke_to_corpus_closure_to_corpus_closure,
    __invoke_to_corpus_closure_u8, __invoke_try_read_corpus_from_files_closure,
    __invoke_ts_simd256_verify_scope_closure, __invoke_usize_impl, __invoke_usize_once_impl,
    __invoke_value_serializer_test_with_host_object_closure_object,
    __invoke_value_serializer_test_with_host_object_closure_value_serializer_test_with_host_object_closure,
    __invoke_wasm_streaming_more_functions_can_be_serialized_callback_closure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::codegen::code_stub_assembler::{
    LogicalAnyClosure, LogicalAnyClosureBoolT, LogicalAnyClosureTestBodyClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImplInitClosureU8InRangeImpl;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImplU32;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode, AggregatePrinterPrintCorpusValueClosureU8,
    AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::microtask_queue_unittest::{
    MicrotaskQueueTestBufferGrowthTestTestBodyClosure, MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2,
    MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3, MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure,
    MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure, MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure,
    ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::{
    CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure,
    CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure,
};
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
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::libsampler::signals_and_mutexes_unittest::{
    SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure, SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_infra::{
    Add, CheckDataAtKey, CheckKeyAbsent, DeleteByKey, TestSequence, UpdateByKey,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::swiss_name_dictionary_shared_tests::{
    CheckCounts, CheckEnumerationOrder, CheckHasKey, RehashInplace, SharedSwissTableTestsTestEmptyClosure,
    SharedSwissTableTestsTestEmptyClosure_2, SharedSwissTableTestsTestEmptyClosure_3,
    SharedSwissTableTestsTestEmptyClosure_4, SharedSwissTableTestsTestEmptyClosure_5, Shrink,
    TestAddAtBoundariesClosure, TestAllocationClosure, TestAtFullCapacityClosure, TestBeyondInitialGroupClosure,
    TestDeleteAtBoundariesClosure, TestOverwritePresentAtBoundariesClosure, TestReAddSameKeyClosure,
    TestRehashInplaceClosure, TestResize1Closure, TestResize2Closure, TestSameH2Closure, TestShrinkClosure,
    TestShrinkOnDeleteClosure, TestShrinkToInitialClosure, TestSimpleAddClosure, TestSimpleDeleteClosure,
    TestSimpleUpdateClosure, TestUpdateAtBoundariesClosure, VerifyHeap,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::value_serializer_unittest::{
    ValueSerializerTestWithHostObjectClosure, ValueSerializerTestWithHostObjectClosure_2,
    ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4,
    ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2,
    ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure,
};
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
use crate::test_::unittests::wasm::type_canonicalization_fuzztest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::compilation_cache_unittest::TestModuleSharingBetweenIsolatesClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_simd_unittest::RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_unittest::{
    RunWasmI32DivUOnDifferentRegistersClosure, RunWasmI32RemUOnDifferentRegistersClosure,
    RunWasmI32ShrUOnDifferentRegistersClosure, RunWasmI64DivUOnDifferentRegistersClosure,
    RunWasmI64RemUOnDifferentRegistersClosure, RunWasmI64ShrUOnDifferentRegistersClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitrarySimdClosure_2, Closure, FuzzBinopOp,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::streaming_compilation_unittest::{
    RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure,
    RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    BuildTypeClosure, CanonicalizeIndexesClosure, FieldTypePrintClosure, OpShlNumType, PrintFunctionTypeClosure,
    RefTypeKindClosure, SubTypeFixupClosure, SubTypeFixupClosure_2, ValTypePrintClosure, ValueTypeClosure,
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
use crate::third_party::fuzztest::src::fuzztest::domain_core::ConstructorOfClosure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::fuzzing_bit_gen::InvokeMockClosure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::init_fuzztest::{ListRegisteredTestsClosure, RunSpecifiedFuzzTestClosure};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::register_absl_fuzzing_mocks;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImpl1, AggregateOfImpl3, AggregateOfImpl4, AggregateOfImplInitClosure,
    AggregateOfImplInitClosureThenSettleKind, AggregateOfImplInitClosure_2, AggregateOfImplInitClosure_3,
    AggregateOfImplInitClosure_4,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImplBool};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::NodeCountClosure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplInitClosure, MapImplInitClosureU32, MapImplInitClosure_2, ReversibleMapImplInitClosure,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{NextStateClosure, StateTransition};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::VariantOfImplFunctionType;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{
    FixtureDriverTestClosure, FixtureDriverTestClosure_2,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::{
    GTestTestAdaptorTestBodyClosure, RegisterFuzzTestsAsGoogleTestsClosure,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::register_absl_fuzzing_mocks::{
    ImplBernoulli, ImplBeta, ImplExponential, ImplGaussian, ImplLogUniform, ImplPoisson, ImplUniform, ImplZipf,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::registry::GetFuzzTestFuzzerFactoryClosure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTest, FuzzTestFuzzer, FuzzTestFuzzerImpl, FuzzTestFuzzerImplInput, HandleCrashClosure,
    MinimizeCorpusIfInMinimizationModeClosure, OldSignalHandler, PopulateFromSeedsClosure,
    ReadReproducerToMinimizeClosure, RunInFuzzingModeClosure, RunInUnitTestModeClosure, RunOneInputClosure,
    RuntimeClosure, RuntimeWatchdog, TryReadCorpusFromFilesClosure,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{
    BinaryOutputVisitor, FromCorpusClosure, IRObject, IRObjectToCorpusClosure, OutputVisitor,
};
#[cfg(feature = "v8")]
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
#[cfg(feature = "v8")]
use crate::include::cppgc::persistent::BasicPersistent;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::MaybeLocal;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::MemoryRange;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::lib::algorithm::{CallWithValueAndValue, InvokeScheduleClosure};
#[cfg(feature = "v8")]
use crate::lib::functional::InvokeTryReduceArrayForEachClosure;
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::FormattedValue;
#[cfg(feature = "v8")]
use crate::lib::tuple::{InvokeCheckType, InvokeFn2Registers, InvokeFnRegister, InvokeFnWithArgs};
#[cfg(feature = "v8")]
use crate::lib::variant::{
    DestroyClosure, Destroy_2, InvokeGenericConstructClosure, InvokeHashValueClosure, __alt, __convert_to_bool,
    __value_visitor,
};
#[cfg(feature = "v8")]
use crate::src::base::container_utils::{AllEqualClosureNodeUses, AllEqualClosureOpIndex, AllOfClosure};
#[cfg(feature = "v8")]
use crate::src::baseline::baseline_compiler;
#[cfg(feature = "v8")]
use crate::src::baseline::baseline_compiler::{TryEmitInlineSmiCompareClosure, TryEmitInlineSmiCompareClosure_2};
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::bailout_reason::AbortReason;
#[cfg(feature = "v8")]
use crate::src::codegen::label::{Label, LabelDistance};
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::TNode;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::compiler::node;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{Instruction, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::{
    InstructionSchedulerScheduleClosure_2, InstructionSchedulerScheduleClosure_3,
    InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2, ScheduleGraphNode,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, CasesSortedByValueClosure};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{
    ActiveLiveRange, BlockStart, InactiveLiveRange, LifetimePosition, LiveRange, LiveRangeOrdering, TopLevelLiveRange,
    UseInterval,
};
#[cfg(feature = "v8")]
use crate::src::compiler::bytecode_analysis::LoopInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::{EffectGraphReducerReduction, EscapeAnalysisClosure};
#[cfg(feature = "v8")]
use crate::src::compiler::graph_assembler::{
    MaybeRabGsabClosure, TryComputeStaticElementShiftClosure, TryComputeStaticElementSizeClosure,
};
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{JSFunctionRef, MapRef};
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
use crate::src::compiler::js_operator::{HashValueClosure, OpShl, PrintEmbeddedHintParameterClosure};
#[cfg(feature = "v8")]
use crate::src::compiler::js_type_hint_lowering::BuildDeoptIfFeedbackIsInsufficientClosure;
#[cfg(feature = "v8")]
use crate::src::compiler::js_typed_lowering::{
    JSTypedLoweringReduceJSLoadContextClosure, JSTypedLoweringReduceJSLoadContextClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::compiler::linkage::CallDescriptor;
#[cfg(feature = "v8")]
use crate::src::compiler::map_inference::{AnyOfInstanceTypesUnsafeClosure, MapInferenceAllOfInstanceTypesUnsafeClosure};
#[cfg(feature = "v8")]
use crate::src::compiler::pipeline::{
    NewBytecodeHandlerCompilationJobClosure, NewBytecodeHandlerCompilationJobTSAClosure,
    NewCSLinkageCodeStubBuiltinCompilationJobClosure, NewJSLinkageCodeStubBuiltinCompilationJobClosure,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assembler::{
    Asm_2, AssemblerOpInterface, GraphEmitter, ReduceIfReachableComparison, ReduceIfReachableConstant, ReducerBase,
    Resolve, ResolveAllClosure, StackBottom, WasmCallBuiltinThroughJumptableClosure,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::{Block, Graph};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::ReduceInputGraphBranchClosure;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, ConstOrV, OpIndex, V, Word32, Word64, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::machine_lowering_reducer::{
    MachineLoweringReducer, MachineLoweringReducerCreateSubstringClosure,
    MachineLoweringReducerCreateSubstringClosure_2, ReduceDoubleArrayMinMaxClosure, ReduceNewArrayClosure,
    ReduceStringLocaleCompareIntlClosure,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::SwitchOpCase;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::representations::WordRepresentation;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::type_inference_reducer::{
    AnalyzeClosure, GetType, TypeInferenceReducer, TypeInferenceReducerRefineTypesAfterBranchClosure,
    TypeInferenceReducerRefineTypesAfterBranchClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::typer::{
    AddClosure, DivideClosure, MaxClosure, MinClosure, MultiplyClosure, PowerClosure, SubtractClosure,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecAnalyzerClosure;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure,
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::copies::base::once;
#[cfg(feature = "v8")]
use crate::src::copies::base::once::CallOnceClosureCodeRange;
#[cfg(feature = "v8")]
use crate::src::copies::lib::algorithm::MaxElementCallClosure;
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::{
    TupleI16, TupleStandardCharacterSetU32, TupleU16, TupleU16I16, TupleU16I32, TupleU16StackCheckFlag, TupleU16U16,
    TupleU16U32, TupleU32U32, TupleWord32ConstOrV,
};
#[cfg(feature = "v8")]
use crate::src::copies::lib::type_traits::{
    __invoke_active_live_range, __invoke_all_equal_closure_node, __invoke_all_equal_closure_op_index,
    __invoke_all_of_closure, __invoke_all_of_instance_types_unsafe_closure,
    __invoke_all_of_instance_types_unsafe_closure_2, __invoke_allocate_external_backing_store_closure,
    __invoke_any_of_instance_types_unsafe_closure, __invoke_args_no_spread_closure, __invoke_args_no_spread_closure_2,
    __invoke_block_start, __invoke_bool, __invoke_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure,
    __invoke_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_2,
    __invoke_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_3,
    __invoke_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_4,
    __invoke_build_element_load_on_js_array_or_js_object_closure, __invoke_build_wasm_stack_entry_wrapper_closure,
    __invoke_build_wasm_stack_entry_wrapper_closure_2, __invoke_call_closure_isize,
    __invoke_clear_all_debugger_hints_closure, __invoke_clear_flushed_js_functions_closure,
    __invoke_clear_unstable_node_aspects_for_elements_transition_closure,
    __invoke_collect_temporary_native_context_tags_closure, __invoke_compact_microtask_queues_closure,
    __invoke_complete_inobject_slack_tracking_closure, __invoke_complete_inobject_slack_tracking_closure_2,
    __invoke_declares_locals_closure, __invoke_empty_closure, __invoke_entry_position_less, __invoke_erase_if_closure,
    __invoke_escape_analysis_closure, __invoke_fn_bool, __invoke_fn_checked_internalized_string,
    __invoke_fn_deoptimize_reason, __invoke_fn_fn_register, __invoke_fn_fn_register_snapshot,
    __invoke_fn_function_entry_stack_check, __invoke_fn_instance_type, __invoke_fn_maglev_assembler_i32,
    __invoke_fn_maglev_assembler_i32_2, __invoke_fn_maglev_assembler_register,
    __invoke_fn_maglev_assembler_zone_label_ref, __invoke_fn_node, __invoke_fn_object_conversion,
    __invoke_fn_reduce_interrupt_budget_type, __invoke_fn_register_maglev_assembler, __invoke_fn_register_register,
    __invoke_fn_register_snapshot_migrate_map_if_needed, __invoke_fn_register_snapshot_register,
    __invoke_fn_register_snapshot_zone_label_ref, __invoke_fn_register_snapshot_zone_label_ref_2,
    __invoke_fn_register_zone_label_ref, __invoke_fn_variable_mode, __invoke_fn_zone_label_ref,
    __invoke_for1_zero_until_closure, __invoke_for1_zero_until_closure_2, __invoke_for_zero_until_closure,
    __invoke_for_zero_until_closure_2, __invoke_get_private_members_closure, __invoke_get_private_members_closure_2,
    __invoke_get_variable_info_closure, __invoke_heap_snapshot, __invoke_inactive_live_range, __invoke_inputs_closure,
    __invoke_inputs_closure_2, __invoke_is_empty_closure_context_worklist_pair,
    __invoke_js_call_reducer_assembler_closure, __invoke_local_closure, __invoke_maglev_graph_builder_closure,
    __invoke_maglev_graph_builder_closure_2, __invoke_maybe_rab_gsab_closure, __invoke_member_canonical_equality,
    __invoke_new_bytecode_handler_compilation_job_closure, __invoke_new_bytecode_handler_compilation_job_tsa_closure,
    __invoke_new_cs_linkage_code_stub_builtin_compilation_job_closure, __invoke_new_instance_closure,
    __invoke_new_js_linkage_code_stub_builtin_compilation_job_closure, __invoke_out_of_line_allocate_impl_closure,
    __invoke_pop_context_closure, __invoke_pop_context_closure_2, __invoke_populate_resolved_options_closure,
    __invoke_process_js_weak_refs_closure, __invoke_process_weak_cells_closure,
    __invoke_reduce_array_prototype_index_of_includes_closure, __invoke_reduce_array_prototype_reduce_closure,
    __invoke_reduce_array_prototype_reduce_closure_2, __invoke_reduce_array_prototype_reduce_closure_3,
    __invoke_reduce_array_prototype_reduce_closure_4, __invoke_reduce_js_load_context_closure,
    __invoke_reduce_js_load_context_closure_2, __invoke_reduce_string_prototype_slice_closure,
    __invoke_reduce_string_prototype_substring_closure, __invoke_release_up_to_closure,
    __invoke_remove_all_coverage_infos_closure, __invoke_rewire_loop_connections_closure, __invoke_rpo_number,
    __invoke_schedule_closure, __invoke_schedule_closure_3, __invoke_scope_object_closure,
    __invoke_set_more_functions_can_be_serialized_callback_closure,
    __invoke_set_more_functions_can_be_serialized_callback_closure_2, __invoke_share_work_closure,
    __invoke_sleep_in_safepoint_closure, __invoke_spill_slot_info, __invoke_stack_args_closure,
    __invoke_switch_op_case_closure, __invoke_try_allocate_and_partially_commit_memory_closure,
    __invoke_try_allocate_and_partially_commit_memory_closure_2, __invoke_try_build_element_access_on_string_closure,
    __invoke_try_build_element_access_on_typed_array_closure, __invoke_try_build_new_cons_string_closure,
    __invoke_try_build_new_cons_string_closure_2, __invoke_try_compute_static_element_shift_closure,
    __invoke_try_compute_static_element_size_closure, __invoke_try_cse_closure_check_type,
    __invoke_try_find_node_closure, __invoke_try_reduce_array_for_each_closure,
    __invoke_try_reduce_array_for_each_closure_2, __invoke_try_reduce_array_map_closure_try_reduce_array_map_closure,
    __invoke_try_reduce_array_map_closure_value_node, __invoke_try_reduce_array_map_closure_value_node_2,
    __invoke_try_reduce_array_map_closure_value_node_move, __invoke_try_reduce_type_of_closure_branch_builder,
    __invoke_try_reduce_type_of_closure_try_reduce_type_of_closure,
    __invoke_try_reduce_type_of_closure_try_reduce_type_of_closure_2, __invoke_u32_builtin_lookup_entry,
    __invoke_u32_spill_slot_info, __invoke_u32_usize, __invoke_wasm_revec_analyzer_closure,
};
#[cfg(feature = "v8")]
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::HashtableFreeFunctionsAccessEraseIfClosure;
#[cfg(feature = "v8")]
use crate::src::debug::debug::{ClearAllDebuggerHintsClosure, RemoveAllCoverageInfosClosure};
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface::{GetPrivateMembersClosure, GetPrivateMembersClosure_2};
#[cfg(feature = "v8")]
use crate::src::debug::debug_scopes::{
    DeclaresLocalsClosure, GetVariableInfoClosure, ScopeIteratorScopeType, ScopeObjectClosure,
};
#[cfg(feature = "v8")]
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
#[cfg(feature = "v8")]
use crate::src::execution::isolate;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::CompactMicrotaskQueuesClosure;
#[cfg(feature = "v8")]
use crate::src::execution::microtask_queue::MicrotaskQueue;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
#[cfg(feature = "v8")]
use crate::src::handles::maybe_handles::MaybeDirectHandle;
#[cfg(feature = "v8")]
use crate::src::handles::traced_handles::TryFindNodeClosure;
#[cfg(feature = "v8")]
use crate::src::heap::base::worklist::WorklistLocal;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::object_allocator::OutOfLineAllocateImplClosure;
#[cfg(feature = "v8")]
use crate::src::heap::factory_base::NewJSDispatchHandleClosure;
#[cfg(feature = "v8")]
use crate::src::heap::heap::{AllocateExternalBackingStoreClosure, Heap};
#[cfg(feature = "v8")]
use crate::src::heap::local_heap::{
    ExecuteBackgroundThreadWhileParkedClosure, ExecuteMainThreadWhileParkedClosure, ExecuteWhileParkedClosure,
    LocalHeap, ParkAndExecuteCallback, ParkAndExecuteCallbackExecuteJobImplClosure, SleepInSafepointClosure,
};
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::{ClearFlushedJsFunctionsClosure, ProcessJSWeakRefsClosure};
#[cfg(feature = "v8")]
use crate::src::heap::marking_worklist::{
    ContextWorklistPair, LocalClosure, MarkingWorklistsIsEmptyClosure, MarkingWorklistsLocalPopContextClosure,
    MarkingWorklistsLocalPopContextClosure_2, MarkingWorklistsPrintClosure, ShareWorkClosure,
};
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, ReleaseUpToClosure};
#[cfg(feature = "v8")]
use crate::src::heap::scavenger::ProcessWeakCellsClosure;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_map_inference;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_assembler::{
    MaglevAssembler, PushArgumentsForBuiltinClosure, ValueIsCompressed, ZoneLabelRef,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_cse::{FastHashCombine, FastHashCombineFloat64, HashNodeClosure};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph_builder::{
    AllOfInstanceTypesUnsafeClosure, BuildElementLoadOnJSArrayOrJSObjectClosure, MaglevGraphBuilder,
    MaglevGraphBuilderBuildVirtualArgumentsObjectClosure, MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2,
    MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3, MaglevGraphBuilderClosure, MaglevGraphBuilderClosure_2,
    MaglevGraphBuilderTryBuildNewConsStringClosure, MaglevGraphBuilderTryBuildNewConsStringClosure_2,
    MaglevGraphBuilderTryBuildProxyPropertyAccessClosure, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2,
    MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3, MaglevGraphBuilderTryReduceArrayForEachClosure,
    MaglevGraphBuilderTryReduceArrayForEachClosure_2, MaglevGraphBuilderTryReduceArrayMapClosure,
    MaglevGraphBuilderTryReduceArrayMapClosure_2, MaglevGraphBuilderTryReduceArrayMapClosure_3,
    MaglevGraphBuilderTryReduceArrayMapClosure_4, MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3, MaglevGraphBuilderVisitCompareOperationClosure,
    MaglevGraphBuilderVisitCompareOperationClosure_2, MaglevGraphBuilderVisitCompareOperationClosure_3,
    MaglevGraphBuilderVisitCompareOperationClosure_4, MaglevGraphBuilderVisitCompareOperationClosure_5,
    MaglevGraphBuilderVisitCompareOperationClosure_6, TryBuildElementAccessOnStringClosure,
    TryBuildElementAccessOnTypedArrayClosure, TryBuildNamedAccessClosure,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    Abort, Arg, ArgsFromToClosure, BuiltinStringPrototypeCharCodeOrCodePointAt,
    BuiltinStringPrototypeCharCodeOrCodePointAtMode, CallWithSpreadArgsNoSpreadClosure, ChangeFloat64ToHoleyFloat64,
    ChangeInt32ToFloat64, ChangeIntPtrToFloat64, ChangeUint32ToFloat64, CheckInstanceType, CheckMaglevType, CheckType,
    CheckValueEqualsString, CheckedFloat64ToInt32, CheckedHoleyFloat64ToFloat64, CheckedHoleyFloat64ToInt32,
    CheckedIntPtrToInt32, CheckedInternalizedString, CheckedNumberOrOddballToFloat64,
    CheckedNumberOrOddballToHoleyFloat64, CheckedNumberToFloat64, CheckedNumberToInt32, CheckedSmiUntag,
    CheckedUint32ToInt32, ConstInput, ConstructWithSpreadArgsNoSpreadClosure, ConvertHoleToUndefined, Deopt,
    Float64ToTagged, FunctionEntryStackCheck, HoleyFloat64ToTagged, Input, Int32Add, Int32Subtract, Int32ToNumber,
    IntPtrToNumber, LoadContextSlot, LoadFixedArrayElement, LoadFixedDoubleArrayElement,
    LoadHoleyFixedDoubleArrayElement, LoadTaggedField, MigrateMapIfNeeded, Node, NodeBaseInputsClosure,
    NodeBaseInputsClosure_2, NodeTMixin, RegisterSnapshot, RootConstant, SmiConstant, StackArgsClosure,
    StoreContextSlotWithWriteBarrier, StringAt, ToNumberOrNumeric, Trap, TruncateUint32ToInt32, Uint32ToNumber,
    UnsafeFloat64ToHoleyFloat64, UnsafeHoleyFloat64ToFloat64, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag, ValueNode, VarargsNodeTMixin,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_known_node_aspects::{
    KnownNodeAspects, KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_loop_peeler::{ExitEdge, RewireLoopConnectionsClosure};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_post_hoc_optimizations_processors::{
    FindExpression, FindExpressionWith2Args, FindExpressionWithArgs, TryCSEClosure,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{
    AttachExtraInfoAndAddToGraph, BranchBuilder, BranchResult, EmitAbruptBlockEnd, FlushNodesToBlockClosure,
    MaglevReducer, MaglevReducerBuildFloat64SignClosure, MaglevReducerBuildFloat64SignClosure_2,
    MaglevReducerBuildFloat64SignClosure_3, MaglevReducerBuildFloat64SignClosure_4,
    MaglevReducerBuildFloat64SignClosure_5, MaglevReducerBuildInt32MaxClosure, MaglevReducerBuildInt32MaxClosure_2,
    MaglevReducerBuildInt32MaxClosure_3, MaglevReducerBuildInt32MinClosure, MaglevReducerBuildInt32MinClosure_2,
    MaglevReducerBuildInt32SignClosure, MaglevReducerBuildInt32SignClosure_2, MaglevReducerBuildInt32SignClosure_3,
    MaglevReducerBuildInt32SignClosure_4, MaglevReducerBuildInt32SignClosure_5, MaglevReducerEagerDeoptFrameScope,
    MaglevReducerLazyDeoptFrameScope, MaglevReducerTryReduceArrayPrototypeAtClosure,
    MaglevReducerTryReduceArrayPrototypeAtClosure_2, MaglevReducerTryReduceArrayPrototypeAtClosure_3,
    MaglevReducerTryReduceArrayPrototypeAtClosure_4, MaglevReducerTryReduceArrayPrototypeAtClosure_5,
    MaglevReducerTryReduceArrayPrototypeAtClosure_6, MaglevReducerTryReduceArrayPrototypeAtClosure_7,
    MaglevReducerTryReduceStringPrototypeCharAtClosure, MaglevReducerTryReduceStringPrototypeCharAtClosure_2,
    MaglevReducerTryReduceStringPrototypeCharCodeAtClosure, MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2,
    MaglevReducerTryReduceStringPrototypeCodePointAtClosure, MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2,
    MaglevReducerTryReduceStringPrototypeSliceClosure, MaglevReducerTryReduceStringPrototypeSliceClosure_2,
    ReduceResult, Select, SelectBuildFloat64SignClosure, SelectBuildInt32SignClosure,
    SelectTryReduceArrayPrototypeAtClosure, TryWithArrayIterationArgsClosure, TryWithArrayIterationArgsClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc::SpillSlotInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::x64::maglev_assembler_x64::{PushAllHelper, PushReverse, PushWithMasm};
#[cfg(feature = "v8")]
use crate::src::maglev::x64::maglev_ir_x64::ReduceInterruptBudgetType;
#[cfg(feature = "v8")]
use crate::src::objects::backing_store::{
    BackingStoreTryAllocateAndPartiallyCommitMemoryClosure, BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2,
};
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
use crate::src::objects::js_locale::GetKeywordValuesFromLocaleClosure;
#[cfg(feature = "v8")]
use crate::src::objects::js_plural_rules_internal::PopulateResolvedOptionsClosure;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::map_updater::{
    MapUpdaterCompleteInobjectSlackTrackingClosure, MapUpdaterCompleteInobjectSlackTrackingClosure_2,
};
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Object, ObjectConversion};
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Boolean;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
#[cfg(feature = "v8")]
use crate::src::objects::templates::NewInstanceClosure;
#[cfg(feature = "v8")]
use crate::src::objects::union::Number;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::{CollectTemporaryNativeContextTagsClosure, HeapSnapshot};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::CpuProfile;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::Tree;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecodes::{
    BytecodeOperandNamesOperandAdvanceCpAndGoto, BytecodeOperandNamesOperandAdvanceCurrentPosition,
    BytecodeOperandNamesOperandAdvanceRegister, BytecodeOperandNamesOperandAndCheck4Chars,
    BytecodeOperandNamesOperandAndCheckNot4Chars, BytecodeOperandNamesOperandBacktrack,
    BytecodeOperandNamesOperandCheck4Chars, BytecodeOperandNamesOperandCheckAtStart,
    BytecodeOperandNamesOperandCheckBitInTable, BytecodeOperandNamesOperandCheckCharacter,
    BytecodeOperandNamesOperandCheckCharacterAfterAnd, BytecodeOperandNamesOperandCheckCharacterGT,
    BytecodeOperandNamesOperandCheckCharacterInRange, BytecodeOperandNamesOperandCheckCharacterLT,
    BytecodeOperandNamesOperandCheckCharacterNotInRange, BytecodeOperandNamesOperandCheckFixedLengthLoop,
    BytecodeOperandNamesOperandCheckNot4Chars, BytecodeOperandNamesOperandCheckNotAtStart,
    BytecodeOperandNamesOperandCheckNotBackRef, BytecodeOperandNamesOperandCheckNotBackRefBackward,
    BytecodeOperandNamesOperandCheckNotBackRefNoCase, BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward, BytecodeOperandNamesOperandCheckNotCharacter,
    BytecodeOperandNamesOperandCheckNotCharacterAfterAnd, BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd,
    BytecodeOperandNamesOperandCheckPosition, BytecodeOperandNamesOperandCheckSpecialClassRanges,
    BytecodeOperandNamesOperandClearRegisters, BytecodeOperandNamesOperandGoTo,
    BytecodeOperandNamesOperandIfRegisterEqPos, BytecodeOperandNamesOperandIfRegisterGE,
    BytecodeOperandNamesOperandIfRegisterLT, BytecodeOperandNamesOperandLoad2CurrentChars,
    BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked, BytecodeOperandNamesOperandLoad4CurrentChars,
    BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked, BytecodeOperandNamesOperandLoadCurrentCharacter,
    BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked, BytecodeOperandNamesOperandPopRegister,
    BytecodeOperandNamesOperandPushBacktrack, BytecodeOperandNamesOperandPushRegister,
    BytecodeOperandNamesOperandReadCurrentPositionFromRegister,
    BytecodeOperandNamesOperandReadStackPointerFromRegister, BytecodeOperandNamesOperandSetCurrentPositionFromEnd,
    BytecodeOperandNamesOperandSetRegister, BytecodeOperandNamesOperandSkipUntilBitInTable,
    BytecodeOperandNamesOperandSkipUntilChar, BytecodeOperandNamesOperandSkipUntilCharAnd,
    BytecodeOperandNamesOperandSkipUntilCharOrChar, BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
    BytecodeOperandNamesOperandSkipUntilOneOfMasked, BytecodeOperandNamesOperandSkipUntilOneOfMasked3,
    BytecodeOperandNamesOperandWriteCurrentPositionToRegister, BytecodeOperandNamesOperandWriteStackPointerToRegister,
    ForEachOperandClosure,
};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_code_generator::GetArgumentValuesAsTupleClosure;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_interpreter::{
    RawMatchClosure, RawMatchClosure_10, RawMatchClosure_11, RawMatchClosure_12, RawMatchClosure_13,
    RawMatchClosure_14, RawMatchClosure_15, RawMatchClosure_16, RawMatchClosure_17, RawMatchClosure_18,
    RawMatchClosure_19, RawMatchClosure_2, RawMatchClosure_20, RawMatchClosure_21, RawMatchClosure_22,
    RawMatchClosure_23, RawMatchClosure_24, RawMatchClosure_25, RawMatchClosure_26, RawMatchClosure_27,
    RawMatchClosure_28, RawMatchClosure_29, RawMatchClosure_3, RawMatchClosure_30, RawMatchClosure_31,
    RawMatchClosure_32, RawMatchClosure_33, RawMatchClosure_34, RawMatchClosure_35, RawMatchClosure_36,
    RawMatchClosure_37, RawMatchClosure_38, RawMatchClosure_39, RawMatchClosure_4, RawMatchClosure_40,
    RawMatchClosure_41, RawMatchClosure_42, RawMatchClosure_43, RawMatchClosure_44, RawMatchClosure_45,
    RawMatchClosure_46, RawMatchClosure_47, RawMatchClosure_48, RawMatchClosure_49, RawMatchClosure_5,
    RawMatchClosure_50, RawMatchClosure_51, RawMatchClosure_52, RawMatchClosure_53, RawMatchClosure_54,
    RawMatchClosure_55, RawMatchClosure_56, RawMatchClosure_6, RawMatchClosure_7, RawMatchClosure_8, RawMatchClosure_9,
};
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
#[cfg(feature = "v8")]
use crate::src::snapshot::embedded::embedded_data::BuiltinLookupEntry;
#[cfg(feature = "v8")]
use crate::src::utils::sparse_bit_vector::EmptyClosure;
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::{CanonicalEquality, CanonicalType};
#[cfg(feature = "v8")]
use crate::src::wasm::module_decoder_impl::DecodeExportSectionClosure;
#[cfg(feature = "v8")]
use crate::src::wasm::stacks::GetBufferSizeAndAlignmentForClosure;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::{DebugSideTableEntry, EntryPositionLess};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_js::{
    ImplSetMoreFunctionsCanBeSerializedCallbackClosure, WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure,
};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::{WasmExport, WasmMemory};
#[cfg(feature = "v8")]
use crate::src::zone::zone::Zone;
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::StableSortClosure;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::FirstLessThan;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::Maybe;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::mutex;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::types::span::Span;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::{InvokeLookupCallableClosure, InvokeOptimizeCfgClosure};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{
    InvokePrintCorpusValueClosure, __policy_storage, function_2, function_3, function_4, function_6,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{ConstructAtCopyAssignable, ConstructInPlaceIndexT, NewWithInPlaceIndexTAndArgs};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{
    OptionalI32Array, OptionalI32Tuple, OptionalI32TupleBool, OptionalI32TupleU8, OptionalStringBasicString,
    OptionalU32Tuple, OptionalU8Vector,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{
    InvokeInitClosure, InvokeInitClosureI32, InvokeInitClosureSimd128, InvokeInitClosureSimd128With2Args,
    InvokeInitClosureSimd128WithArgs, InvokeInitClosureU8, InvokeTestClosure, NewWithMean, TupleI32I32U8,
    TupleI32I32U8Allocator, tuple_1_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::in_place_index_t;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::Flags;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::RequireCustomCorpusType;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinterPrintCorpusValueClosure, AggregatePrinterPrintCorpusValueClosureNo,
    AggregatePrinterPrintCorpusValueClosureNo_2, AggregatePrinterPrintCorpusValueClosure_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    ActionIgnoreArgs, OnceAction, OnceImpl, ReturnActionImpl,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestProperty;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_callbacks::{GCCallbackFlags, GCType};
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
use crate::include::v8_promise::Promise;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_wasm::CompiledWasmModule;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::{thread, variant};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::str_format::FormatRawSink;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    AssignAlt, GenericConstructClosure, InvokePrintClosure, UnionAvailable, __assignment, __copy_constructor,
    __traits_3,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::builtins::builtins_collections_gen::{CallValue, CallValue_2};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::code_stub_assembler;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::code_stub_assembler::{
    CodeStubAssemblerLoadMapBackPointerClosure, OffsetOfDataStart_2, SelectConstantClosure, SelectConstantClosure_2,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::{BoolT, Float64T, Int32T, IntPtrT, UintPtrT};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::LocationOperand;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::code_assembler::{CodeAssemblerCheckedNode, CodeAssemblerLabel, TypedCodeAssemblerVariable};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node_observer::{NodeObserverObservation, ObservableNodeState};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::type_traits::__invoke_call_once_closure_2;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::code::Code;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::contexts::Context;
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
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_object::HeapObject;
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
use crate::src::objects::string::InternalizedString;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::ReadOnly;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged_index::TaggedIndex;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::{JSAny, JSAnyNotSmi, JSPrototype, Union};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::RefTypeKind;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integral_constant<_Tp> {
    pub _empty: u8,
    pub _of: PhantomData<_Tp>,
}

pub type false_type = integral_constant<bool>;

impl false_type {
    #[inline]
    pub unsafe fn to_value_type<const V: bool>(self) -> bool { V }
}

impl integral_constant<usize> {
    #[inline]
    pub unsafe fn to_value_type<const V: usize>(self) -> usize { V }
}

pub trait CallWith2Iterators<Iterators0, T>: Sized {
    unsafe fn call(&self, iterators: Ptr<Iterators0>, iterators_2: Ptr<Ptr<T>>);
}

pub trait CallWith2ThisIterators<T, U, V>: Sized {
    unsafe fn call(&self, this_iterators: Ptr<T>, this_iterators_2: Ptr<U>) -> tuple_2<Ptr<V>, Ptr<U>>;
}

#[cfg(feature = "builtins")]
pub trait CallWithTable<TableType>: Sized {
    unsafe fn call(&self, table: TNode<TableType>, index: TNode<IntPtrT>);
}

pub trait CallWithHint<hint_auto>: Sized {
    unsafe fn call(&self, hint: hint_auto) -> usize;
}

pub trait CallWithMonostate<h_auto>: Sized {
    unsafe fn call(&self, h: h_auto) -> bool;
}

#[cfg(feature = "v8")]
pub trait CallWithArgsBigint<T, U, args_auto0, V>: Sized {
    unsafe fn call(&self, args: T) -> TupleV<index::V<U>>;
}

pub trait CallWithF32<T>: Sized {
    unsafe fn call(&self, a: T, b: T) -> T;
}

pub trait CallWithF32_7<T>: Sized {
    unsafe fn call(&self, a: T, b: T) -> T;
}

pub trait CallWithF32_5<T>: Sized {
    unsafe fn call(&self, a: T, b: T) -> T;
}

pub trait CallWithF32_2<T>: Sized {
    unsafe fn call(&self, a: T, b: T) -> T;
}

pub trait CallWithF32_4<T>: Sized {
    unsafe fn call(&self, a: T, b: T) -> T;
}

pub trait CallWithF32_3<T>: Sized {
    unsafe fn call(&self, a: T, b: T) -> T;
}

pub trait CallWithF32_6<T>: Sized {
    unsafe fn call(&self, a: T, b: T) -> T;
}

pub trait CallWith2Ops<
    T,
    ops_auto0,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: u8,
    const N2_2: u8,
>: Sized
{
    unsafe fn call(&self, ops: ops_auto0, ops_2: ops_auto0);
}

pub trait CallWithOps<T, ops_auto0, const N: i32>: Sized {
    unsafe fn call(&self, ops: ops_auto0);
}

pub trait CallWith3Ops<
    T,
    ops_auto0,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
>: Sized
{
    unsafe fn call(&self, ops: ops_auto0, ops_2: ops_auto0, ops_3: ops_auto0);
}

#[cfg(feature = "v8")]
pub trait CallWith4Ops: Sized {
    unsafe fn call(
        &self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    );
}

pub trait CallWith6Ops<
    T,
    ops_auto0,
    const N: u8,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
>: Sized
{
    unsafe fn call(
        &self,
        ops: ops_auto0,
        ops_2: ops_auto0,
        ops_3: ops_auto0,
        ops_4: ops_auto0,
        ops_5: ops_auto0,
        ops_6: ops_auto0,
    );
}

pub trait CallWith7Ops<
    T,
    ops_auto0,
    const N: u8,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
>: Sized
{
    unsafe fn call(
        &self,
        ops: ops_auto0,
        ops_2: ops_auto0,
        ops_3: ops_auto0,
        ops_4: ops_auto0,
        ops_5: ops_auto0,
        ops_6: ops_auto0,
        ops_7: ops_auto0,
    );
}

#[cfg(feature = "v8")]
pub trait CallWith12Ops: Sized {
    unsafe fn call(
        &self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    );
}

#[cfg(feature = "v8")]
pub trait CallWith20Ops: Sized {
    unsafe fn call(
        &self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_13: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_14: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_15: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_16: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_17: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_18: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_19: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_20: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    );
}

pub trait CallWithOps_2<T, U, ops_auto0, const N: u8, const M: u8, const K: i32>: Sized {
    unsafe fn call(&self, ops: ops_auto0) -> U;
}

pub trait CallWithIndex: Sized {
    unsafe fn call(&self, index: usize, offset: i32);
}

pub trait CallWithValAndVal<T, val_auto>: Sized {
    unsafe fn call(&self, val: T);
}

#[cfg(feature = "unittests")]
pub trait CallWithNumType_2<T, t_auto>: Sized {
    unsafe fn call(&self, t: T) -> ValueType;
}

pub trait CallWithNumType<t_auto>: Sized {
    unsafe fn call(&self, t: Ptr<t_auto>);
}

pub trait CallWithArrayTypeMut_3<T>: Sized {
    unsafe fn call(&self, t: Ptr<T>);
}

pub trait CallWithArrayTypeMut_2<t_auto>: Sized {
    unsafe fn call(&self, t: Ptr<t_auto>);
}

pub trait CallWithArrayTypeMut<t_auto>: Sized {
    unsafe fn call(&self, t: Ptr<t_auto>);
}

pub trait CallWithArrayType<t_auto>: Sized {
    unsafe fn call(&self, t: Ptr<t_auto>);
}

#[cfg(feature = "unittests")]
pub trait CallWith4InnerI32<Inner0, Inner1, T, U>: Sized {
    unsafe fn call(
        &self,
        inner: Ptr<Inner0>,
        inner_2: Ptr<Inner1>,
        inner_3: Ptr<Inner1>,
        inner_4: Ptr<ArbitraryImpl<T>>,
    ) -> U;
}

pub trait CallWith2Inner<T, Inner0, Inner1>: Sized {
    unsafe fn call(&self, ret: Ptr<T>, inner: Ptr<Inner0>, inner_2: Ptr<Inner1>);
}

pub trait CallWith3InnerPatternNode<T, U, V, Inner0, Inner1, Inner2>: Sized {
    unsafe fn call(&self, ret: Ptr<tuple<T, U, V>>, inner: Ptr<Inner0>, inner_2: Ptr<Inner1>, inner_3: Ptr<Inner2>);
}

pub trait CallWith4Inner<T, U, V, W, Inner0, Inner1, Inner2, Inner3>: Sized {
    unsafe fn call(
        &self,
        ret: Ptr<tuple_4<T, U, V, W>>,
        inner: Ptr<Inner0>,
        inner_2: Ptr<Inner1>,
        inner_3: Ptr<Inner2>,
        inner_4: Ptr<Inner3>,
    );
}

pub trait CallWithInnerI32<Inner0, T>: Sized {
    unsafe fn call(&self, inner: Ptr<Inner0>) -> T;
}

pub trait CallWithInnerModule<T, Inner0>: Sized {
    unsafe fn call(&self, ret: Ptr<T>, inner: Ptr<Inner0>);
}

pub trait CallWith2InnerDriverActionKind<Inner0, Inner1, T>: Sized {
    unsafe fn call(&self, inner: Ptr<Inner0>, inner_2: Ptr<Inner1>) -> T;
}

pub trait CallWithInner<Inner0, T>: Sized {
    unsafe fn call(&self, inner: Ptr<Inner0>) -> T;
}

pub trait CallWithInnerString<T, Inner0>: Sized {
    unsafe fn call(&self, ret: Ptr<T>, inner: Ptr<Inner0>);
}

pub trait CallWith3Inner<Inner0, Inner1, Inner2, T, U, V>: Sized {
    unsafe fn call(&self, inner: Ptr<Inner0>, inner_2: Ptr<Inner1>, inner_3: Ptr<Inner2>) -> tuple<T, U, V>;
}

pub trait CallWithInnerU32<Inner0, T>: Sized {
    unsafe fn call(&self, inner: Ptr<Inner0>) -> T;
}

pub trait CallWith4ArgsAndArgs<T, U, V, W, args_auto0, args_auto1, args_auto2, args_auto3>: Sized {
    unsafe fn call(&self, args: args_auto0, args_2: args_auto1, args_3: args_auto2, args_4: args_auto3);
}

pub trait CallWith3Args<T, U, V, args_auto0, args_auto1, args_auto2>: Sized {
    unsafe fn call(&self, args: args_auto0, args_2: args_auto1, args_3: args_auto2);
}

pub trait CallWithArgsString<T, args_auto0>: Sized {
    unsafe fn call(&self, args: args_auto0);
}

pub trait CallWith2ArgsI32<T, U, args_auto0, args_auto1>: Sized {
    unsafe fn call(&self, args: args_auto0, args_2: args_auto1);
}

pub trait CallWith2ArgsString<T, U, args_auto0, args_auto1>: Sized {
    unsafe fn call(&self, args: args_auto0, args_2: args_auto1);
}

pub trait CallWithF64<RealType>: Sized {
    unsafe fn call(&self, a: RealType, b: RealType) -> RealType;
}

pub trait CallWithLambda_2<RealType>: Sized {
    unsafe fn call(&self, lambda: RealType) -> RealType;
}

pub trait CallWithMean<RealType>: Sized {
    unsafe fn call(&self, mean: RealType, sigma: RealType) -> RealType;
}

pub trait CallWithI8<IntType>: Sized {
    unsafe fn call(&self, a: IntType, b: IntType, base: IntType) -> IntType;
}

pub trait CallWithLambda<IntType>: Sized {
    unsafe fn call(&self, lambda: f64) -> IntType;
}

pub trait CallWithI8AndValue<IntType>: Sized {
    unsafe fn call(&self, k: IntType, q: f64, v: f64) -> IntType;
}

pub trait Call<R>: Sized {
    unsafe fn call(&self) -> R;
}

#[cfg(feature = "unittests")]
pub trait CallWithTest<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>: Sized {
    unsafe fn call(&self, test: Ptr<FuzzTest>) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>;
}

pub trait CallWithValueIrObject<T>: Sized {
    unsafe fn call(&self, value: T);
}

pub trait CallWithValue<T>: Sized {
    unsafe fn call(&self, value: T);
}

#[cfg(feature = "unittests")]
pub trait CallWith4Elem<elem_auto2, elem_auto3>: Sized {
    unsafe fn call(
        &self,
        ret: Ptr<IRObject>,
        elem: Ptr<i32>,
        elem_2: Ptr<i32>,
        elem_3: Ptr<elem_auto2>,
        elem_4: Ptr<elem_auto3>,
    );
}

#[cfg(feature = "unittests")]
pub trait CallWithElem<elem_auto0>: Sized {
    unsafe fn call(&self, ret: Ptr<IRObject>, elem: Ptr<elem_auto0>);
}

#[cfg(feature = "unittests")]
pub trait CallWith2Elem<elem_auto0, elem_auto1>: Sized {
    unsafe fn call(&self, ret: Ptr<IRObject>, elem: Ptr<elem_auto0>, elem_2: Ptr<elem_auto1>);
}

pub trait CallWith2Part<T, U, part_auto1, part_auto0>: Sized {
    unsafe fn call(
        &self,
        ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
        part: Ptr<part_auto0>,
        part_2: Ptr<part_auto1>,
    );
}

pub trait CallWithI32<T>: Sized {
    unsafe fn call(&self, t: Ptr<T>);
}

pub trait CallWithArgs<T, U, ArgRefs0>: Sized {
    unsafe fn call(&self, args: Ptr<T>) -> U;
}

pub trait CallWith2Args<T, U, V, ArgRefs1>: Sized {
    unsafe fn call(&self, args: Ptr<T>, args_2: U) -> V;
}

pub trait CallWithVal<T, _ValT>: Sized {
    unsafe fn call(&self, __val: T) -> bool;
}

pub trait CallWithArg<__arg_auto>: Sized {
    unsafe fn call(&self, __arg: __arg_auto);
}

pub trait CallWithU32<_Tp>: Sized {
    unsafe fn call(&self, __x: _Tp, __y: _Tp) -> _Tp;
}

pub trait CallWithI32AndValue<T, _Tp, _Up>: Sized {
    unsafe fn call(&self, __t: T, __u: T) -> bool;
}

#[inline]
pub unsafe fn __invoke<T: Copy>(__args: impl Fn(Ptr<T>) -> bool + Copy, __args_2: Ptr<T>) -> bool { __args(__args_2) }

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __invoke_pick_related_closure<T: Copy>(__args: Ptr<PickRelatedClosure<T>>, __args_2: Ptr<T>) -> bool {
    __args.call(__args_2)
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __invoke_on_added_closure(__args: Ptr<OnAddedClosure>, __args_2: u32, __args_3: u32) -> bool {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_closure_7(__args: impl Fn(usize) -> bool + Copy, __args_2: usize) -> bool { __args(__args_2) }

#[inline]
pub unsafe fn __invoke_closure_3(__args: impl Fn(u32) -> bool + Copy, __args_2: u32) -> bool { __args(__args_2) }

#[inline]
pub unsafe fn __invoke_closure<T: Copy, U: Copy>(
    __args: impl Fn(Ptr<T>, U) -> bool + Copy,
    __args_2: Ptr<T>,
    __args_3: U,
) -> bool {
    __args(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_closure_5(__args: impl Fn(i8) -> bool + Copy, __args_2: i8) -> bool { __args(__args_2) }

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __invoke_mutate_closure(
    __args: Ptr<ExploreMutatorMutateClosure>,
    __args_2: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __args_3: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __invoke_mutate_closure_2(
    __args: Ptr<ProbingMutatorMutateClosure>,
    __args_2: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    __args_3: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_inc_closure<T: Copy, U: Copy>(
    __args: Ptr<IncClosure<T, Ptr<U>>>,
    __args_2: Ptr<T>,
    __args_3: Ptr<Ptr<U>>,
) where
    IncClosure<T, Ptr<U>>: CallWith2Iterators<T, U>,
{
    <IncClosure<T, Ptr<U>> as CallWith2Iterators<T, U>>::call(&__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_deref_closure<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: Ptr<DerefClosure<T, Ptr<U>>>,
    __args_2: Ptr<V>,
    __args_3: Ptr<U>,
) -> tuple_2<Ptr<W>, Ptr<U>>
where
    DerefClosure<T, Ptr<U>>: CallWith2ThisIterators<V, U, W>,
{
    <DerefClosure<T, Ptr<U>> as CallWith2ThisIterators<V, U, W>>::call(&__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_call_once_closure<T: Copy>(__args: Ptr<CallOnceClosure<T>>) { __args.call(); }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_emit_inline_smi_compare_closure_2<const N: u8, const M: i32, const K: i32>(
    __args: Ptr<TryEmitInlineSmiCompareClosure_2<N, M, K>>,
    __args_2: Ptr<Label>,
    __args_3: LabelDistance,
) {
    __args.call(__args_2, __args_3);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_emit_inline_smi_compare_closure<const N: u8, const M: i32, const K: i32>(
    __args: Ptr<TryEmitInlineSmiCompareClosure<N, M, K>>,
    __args_2: Ptr<Label>,
    __args_3: LabelDistance,
) where
    TryEmitInlineSmiCompareClosure<N, M, K>: baseline_compiler::Call,
{
    <TryEmitInlineSmiCompareClosure<N, M, K> as baseline_compiler::Call>::call(&__args, __args_2, __args_3);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_call_receiver_closure<T: Copy>(__args: Ptr<CallReceiverClosure<T>>) -> TNode<JSAny> {
    __args.call()
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_find_ordered_hash_table_entry_for_smi_key_closure<T: Copy>(
    __args: Ptr<FindOrderedHashTableEntryForSmiKeyClosure<T>>,
    __args_2: TNode<Object>,
    __args_3: Ptr<CodeAssemblerLabel>,
    __args_4: Ptr<CodeAssemblerLabel>,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_find_ordered_hash_table_entry_for_string_key_closure<T: Copy>(
    __args: Ptr<FindOrderedHashTableEntryForStringKeyClosure<T>>,
    __args_2: TNode<Object>,
    __args_3: Ptr<CodeAssemblerLabel>,
    __args_4: Ptr<CodeAssemblerLabel>,
) where
    T: CallValue,
{
    __args.call(__args_2, __args_3, __args_4);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_find_ordered_hash_table_entry_for_heap_number_key_closure<T: Copy>(
    __args: Ptr<FindOrderedHashTableEntryForHeapNumberKeyClosure<T>>,
    __args_2: TNode<Object>,
    __args_3: Ptr<CodeAssemblerLabel>,
    __args_4: Ptr<CodeAssemblerLabel>,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_find_ordered_hash_table_entry_for_bigint_key_closure<T: Copy>(
    __args: Ptr<FindOrderedHashTableEntryForBigIntKeyClosure<T>>,
    __args_2: TNode<Object>,
    __args_3: Ptr<CodeAssemblerLabel>,
    __args_4: Ptr<CodeAssemblerLabel>,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_find_ordered_hash_table_entry_for_other_key_closure<T: Copy>(
    __args: Ptr<FindOrderedHashTableEntryForOtherKeyClosure<T>>,
    __args_2: TNode<Object>,
    __args_3: Ptr<CodeAssemblerLabel>,
    __args_4: Ptr<CodeAssemblerLabel>,
) where
    T: CallValue_2,
{
    __args.call(__args_2, __args_3, __args_4);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_transition_and_update_closure<T: Copy, U: Copy>(
    __args: Ptr<TransitionAndUpdateClosure<T, U>>,
    __args_2: TNode<U>,
    __args_3: TNode<IntPtrT>,
) where
    TransitionAndUpdateClosure<T, U>: CallWithTable<U>,
{
    <TransitionAndUpdateClosure<T, U> as CallWithTable<U>>::call(&__args, __args_2, __args_3);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_copy_string_characters_closure<T: Copy>(
    __args: Ptr<CopyStringCharactersClosure<T>>,
    __args_2: TNode<IntPtrT>,
) {
    __args.call(__args_2);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_alloc_and_copy_string_characters_closure<T: Copy>(
    __args: Ptr<AllocAndCopyStringCharactersClosure<T>>,
    __args_2: TNode<IntPtrT>,
) {
    __args.call(__args_2);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_fast_clone_js_object_closure(__args: Ptr<FastCloneJSObjectClosure>, __args_2: TNode<IntPtrT>) {
    __args.call(__args_2);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_lookup_linear_closure<T: Copy, U: Copy>(
    __args: Ptr<LookupLinearClosure<T>>,
    __args_2: TNode<IntPtrT>,
) where
    TNode<Object>: New<TNode<T>, T>,
    U: OffsetOfDataStart_2<T>,
    T: code_stub_assembler::CallValue,
{
    __args.call::<U>(__args_2);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_build_fast_array_for_each_closure<T: Copy>(
    __args: Ptr<BuildFastArrayForEachClosure<T>>,
    __args_2: TNode<IntPtrT>,
) {
    __args.call(__args_2);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_extract_to_fixed_array_closure<T: Copy>(__args: Ptr<ExtractToFixedArrayClosure<T>>) {
    __args.call();
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_fill_fixed_array_with_value_closure_machine_representation<T: Copy>(
    __args: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure<T>>,
    __args_2: MachineRepresentation,
    __args_3: TNode<IntPtrT>,
) {
    __args.call(__args_2, __args_3);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_fill_fixed_array_with_value_closure_heap_object<T: Copy>(
    __args: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_2<T>>,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    __args.call(__args_2, __args_3);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_fill_fixed_array_with_value_closure_heap_object_2<T: Copy>(
    __args: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_3<T>>,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    __args.call(__args_2, __args_3);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_fill_fixed_array_with_value_closure_heap_object_3<T: Copy>(
    __args: Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_4<T>>,
    __args_2: TNode<HeapObject>,
    __args_3: TNode<IntPtrT>,
) {
    __args.call(__args_2, __args_3);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_select_constant_closure<T: Copy>(__args: Ptr<SelectConstantClosure<T>>) -> TNode<T> {
    __args.call()
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_select_constant_closure_2<T: Copy>(__args: Ptr<SelectConstantClosure_2<T>>) -> TNode<T> {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_pop_best_candidate_closure<const N: u8, const M: u8>(
    __args: Ptr<InstructionSchedulerSchedulingQueuePopBestCandidateClosure_2<N, M>>,
    __args_2: Ptr<ScheduleGraphNode>,
) -> bool {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_cases_sorted_by_value_closure(
    __args: Ptr<CasesSortedByValueClosure>,
    __args_2: CaseInfo,
    __args_3: CaseInfo,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_lifetime_position(
    __args: impl Fn(UseInterval, LifetimePosition) -> bool + Copy,
    __args_2: UseInterval,
    __args_3: LifetimePosition,
) -> bool {
    __args(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_closure_2(__args: impl Fn(MapRef) -> bool + Copy, __args_2: MapRef) -> bool { __args(__args_2) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_hash_value_closure<T: Copy>(__args: Ptr<HashValueClosure>, __args_2: T) -> usize
where
    HashValueClosure: CallWithHint<T>,
{
    <HashValueClosure as CallWithHint<T>>::call(&__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_print_embedded_hint_parameter_closure<T: Copy>(
    __args: Ptr<PrintEmbeddedHintParameterClosure>,
    __args_2: T,
) where
    Ptr<ostream>: OpShl<T>,
{
    __args.call(__args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_deopt_if_feedback_is_insufficient_closure<T: Copy>(
    __args: Ptr<BuildDeoptIfFeedbackIsInsufficientClosure>,
    __args_2: T,
) -> bool
where
    BuildDeoptIfFeedbackIsInsufficientClosure: CallWithMonostate<T>,
{
    <BuildDeoptIfFeedbackIsInsufficientClosure as CallWithMonostate<T>>::call(&__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_resolve_all_closure<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    __args: Ptr<ResolveAllClosure<T, U>>,
    __args_2: V,
) -> TupleV<index::V<W>>
where
    ResolveAllClosure<T, U>: CallWithArgsBigint<V, W, X, Y>,
{
    <ResolveAllClosure<T, U> as CallWithArgsBigint<V, W, X, Y>>::call(&__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_resolve_all_closure_word32<T: Copy, U: Copy>(
    __args: Ptr<ResolveAllClosure<T, TupleWord32ConstOrV>>,
    __args_2: Ptr<ConstOrV<Word32, u32>>,
    __args_3: Ptr<ConstOrV<Word32, u32>>,
) -> TupleVV<V<Word32>>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>,
{
    __args.call::<U>(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_resolve_all_closure_object<T: Copy, const N: usize, U: Copy, V: Copy>(
    __args: Ptr<
        ResolveAllClosure<
            T,
            tuple<index::V<Object>, ConstOrV<WordWithBits<N>, U, optional_2<U>>, ConstOrV<Word32, u32>>,
        >,
    >,
    __args_2: index::V<Object>,
    __args_3: Ptr<ConstOrV<WordWithBits<N>, U, optional_2<U>>>,
    __args_4: Ptr<ConstOrV<Word32, u32>>,
) -> tuple<index::V<Object>, index::V<WordWithBits<N>>, index::V<Word32>>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, V>>>>:
        Resolve<WordWithBits<N>, U, optional_2<U>> + ReduceIfReachableConstant<usize>,
{
    __args.call::<V>(__args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_resolve_all_closure_resolve_all_closure<T: Copy>(
    __args: Ptr<ResolveAllClosure<T, tuple_0>>,
) -> tuple_0 {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_wasm_call_builtin_through_jumptable_closure<T: Copy, U: Copy>(
    ret: Ptr<SmallVector<OpIndex, 1>>,
    __args: Ptr<WasmCallBuiltinThroughJumptableClosure<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    __args_2: V<String>,
) {
    __args.call(ret, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_op_index_block(
    __args: impl Fn(OpIndex, Ptr<Block>) -> bool + Copy,
    __args_2: OpIndex,
    __args_3: Ptr<Block>,
) -> bool {
    __args(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_reduce_input_graph_branch_closure(
    __args: Ptr<ReduceInputGraphBranchClosure>,
    __args_2: SwitchOpCase,
    __args_3: SwitchOpCase,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_reduce_new_array_closure<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: Ptr<ReduceNewArrayClosure<T, U>>,
) -> index::V<Word32>
where
    MachineLoweringReducer<T>: Asm_2<U>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
        ReduceIfReachableConstant<usize> + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>,
{
    __args.call::<V, W>()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_reduce_double_array_min_max_closure<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: Ptr<ReduceDoubleArrayMinMaxClosure<T, U>>,
) -> index::V<Word32>
where
    MachineLoweringReducer<T>: Asm_2<U>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
        ReduceIfReachableConstant<usize> + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>,
{
    __args.call::<V, W>()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_create_substring_closure<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: Ptr<MachineLoweringReducerCreateSubstringClosure<T, U>>,
) -> index::V<Word32>
where
    MachineLoweringReducer<T>: Asm_2<U>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
        ReduceIfReachableConstant<usize> + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>,
{
    __args.call::<V, W>()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_create_substring_closure_2<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: Ptr<MachineLoweringReducerCreateSubstringClosure_2<T, U>>,
) -> index::V<Word32>
where
    MachineLoweringReducer<T>: Asm_2<U>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
        ReduceIfReachableConstant<usize> + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>,
{
    __args.call::<V, W>()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_reduce_string_locale_compare_intl_closure<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: Ptr<ReduceStringLocaleCompareIntlClosure<T, U>>,
) -> index::V<Word32>
where
    MachineLoweringReducer<T>: Asm_2<U>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
        ReduceIfReachableConstant<usize> + ReduceIfReachableComparison<index::V<Word64>, WordRepresentation>,
{
    __args.call::<V, W>()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_op_index_closure_2(__args: impl Fn(V<Any>) -> bool + Copy, __args_2: OpIndex) -> bool {
    __args(V::<Any>::from_op_index(__args_2))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_op_index_closure(__args: impl Fn(OpIndex) -> bool + Copy, __args_2: OpIndex) -> bool {
    __args(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_analyze_closure<T: Copy>(
    __args: Ptr<AnalyzeClosure<T>>,
    __args_2: Ptr<ostream>,
    __args_3: Ptr<Graph>,
    __args_4: OpIndex,
) -> bool {
    __args.call(__args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_refine_types_after_branch_closure_refine_types_after_branch_closure<T: Copy>(
    __args: Ptr<TypeInferenceReducerRefineTypesAfterBranchClosure_2<T>>,
    __args_2: OpIndex,
) -> Type
where
    TypeInferenceReducer<T>: GetType,
{
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_refine_types_after_branch_closure_type<T: Copy>(
    __args: Ptr<TypeInferenceReducerRefineTypesAfterBranchClosure<T>>,
    __args_2: OpIndex,
    __args_3: Ptr<Type>,
) {
    __args.call(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_f64(__args: impl Fn(f64) -> bool + Copy, __args_2: f64) -> bool { __args(__args_2) }

#[inline]
pub unsafe fn __invoke_f32(__args: impl Fn(f32) -> bool + Copy, __args_2: f32) -> bool { __args(__args_2) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_add_closure<_Args1: Copy, const N: usize>(
    __args: Ptr<AddClosure<N>>,
    __args_2: _Args1,
    __args_3: _Args1,
) -> _Args1
where
    AddClosure<N>: CallWithF32<_Args1>,
{
    <AddClosure<N> as CallWithF32<_Args1>>::call(&__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_subtract_closure<_Args1: Copy, const N: usize>(
    __args: Ptr<SubtractClosure<N>>,
    __args_2: _Args1,
    __args_3: _Args1,
) -> _Args1
where
    SubtractClosure<N>: CallWithF32_7<_Args1>,
{
    <SubtractClosure<N> as CallWithF32_7<_Args1>>::call(&__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_multiply_closure<_Args1: Copy, const N: usize>(
    __args: Ptr<MultiplyClosure<N>>,
    __args_2: _Args1,
    __args_3: _Args1,
) -> _Args1
where
    MultiplyClosure<N>: CallWithF32_5<_Args1>,
{
    <MultiplyClosure<N> as CallWithF32_5<_Args1>>::call(&__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_divide_closure<_Args1: Copy, const N: usize>(
    __args: Ptr<DivideClosure<N>>,
    __args_2: _Args1,
    __args_3: _Args1,
) -> _Args1
where
    DivideClosure<N>: CallWithF32_2<_Args1>,
{
    <DivideClosure<N> as CallWithF32_2<_Args1>>::call(&__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_min_closure<_Args1: Copy, const N: usize>(
    __args: Ptr<MinClosure<N>>,
    __args_2: _Args1,
    __args_3: _Args1,
) -> _Args1
where
    MinClosure<N>: CallWithF32_4<_Args1>,
{
    <MinClosure<N> as CallWithF32_4<_Args1>>::call(&__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_max_closure<_Args1: Copy, const N: usize>(
    __args: Ptr<MaxClosure<N>>,
    __args_2: _Args1,
    __args_3: _Args1,
) -> _Args1
where
    MaxClosure<N>: CallWithF32_3<_Args1>,
{
    <MaxClosure<N> as CallWithF32_3<_Args1>>::call(&__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_power_closure<_Args1: Copy, const N: usize>(
    __args: Ptr<PowerClosure<N>>,
    __args_2: _Args1,
    __args_3: _Args1,
) -> _Args1
where
    PowerClosure<N>: CallWithF32_6<_Args1>,
{
    <PowerClosure<N> as CallWithF32_6<_Args1>>::call(&__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_closure_4(__args: impl Fn(u8) -> bool + Copy, __args_2: u8) -> bool { __args(__args_2) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_execute_background_thread_while_parked_closure<T: Copy>(
    __args: Ptr<ExecuteBackgroundThreadWhileParkedClosure<T>>,
) where
    LocalHeap: ParkAndExecuteCallbackExecuteJobImplClosure<T>,
{
    __args.call();
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_execute_while_parked_closure<T: Copy>(__args: Ptr<ExecuteWhileParkedClosure<T>>)
where
    LocalHeap: ParkAndExecuteCallback<T>,
{
    __args.call();
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_execute_main_thread_while_parked_closure<T: Copy>(
    __args: Ptr<ExecuteMainThreadWhileParkedClosure<T>>,
) where
    LocalHeap: ParkAndExecuteCallback<T>,
{
    __args.call();
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_increment_or_decrement_closure_smi<const N: u8, const M: i32>(
    __args: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure<N>>,
    __args_2: TNode<Smi>,
    __args_3: Ptr<TypedCodeAssemblerVariable<Smi>>,
    __args_4: Ptr<CodeAssemblerLabel>,
    __args_5: Ptr<TypedCodeAssemblerVariable<Float64T>>,
) -> TNode<Smi> {
    __args.call::<M>(__args_2, __args_3, __args_4, __args_5)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_increment_or_decrement_closure_float64_t<const N: u8, const M: i32>(
    __args: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<N>>,
    __args_2: TNode<Float64T>,
) -> TNode<Float64T> {
    __args.call::<M>(__args_2)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_increment_or_decrement_closure_context<const N: u8, const M: i32>(
    __args: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<N>>,
    __args_2: TNode<Context>,
    __args_3: TNode<HeapObject>,
) -> TNode<HeapObject> {
    __args.call::<M>(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_u16(__args: impl Fn(u16) -> bool + Copy, __args_2: u16) -> bool { __args(__args_2) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_push_arguments_for_builtin_closure<T: Copy, U: Copy, const N: i32>(
    __args: Ptr<PushArgumentsForBuiltinClosure<T, U>>,
    __args_2: U,
) where
    PushAllHelper<U>: PushWithMasm<U> + PushReverse<U>,
{
    __args.call::<N>(__args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_hash_node_closure_hash_node_closure<_Args1: Copy, T: Copy, const N: u16>(
    __args: Ptr<HashNodeClosure<T>>,
    __args_2: Ptr<_Args1>,
) -> usize
where
    usize: FastHashCombine<_Args1, Ptr<_Args1>>,
{
    __args.call_3::<_, N>(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_hash_node_closure_2<_Args1: Copy, _Args2: Copy, T: Copy, const N: u16>(
    __args: Ptr<HashNodeClosure<T>>,
    __args_2: Ptr<_Args1>,
    __args_3: Ptr<_Args2>,
) -> usize
where
    usize: FastHashCombineFloat64<_Args1, _Args2, Ptr<_Args1>, Ptr<_Args2>>,
{
    __args.call_2::<_, _, N>(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_hash_node_closure<T: Copy, const N: u16>(__args: Ptr<HashNodeClosure<T>>) -> usize {
    __args.call::<N>()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_args_from_to_closure<const N: usize, T: Copy>(
    __args: Ptr<ArgsFromToClosure<N, T>>,
    __args_2: i32,
) -> Input
where
    VarargsNodeTMixin<N, NodeTMixin<ValueNode, T>, T>: Arg,
{
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_cse_closure_try_cse_closure<_Args1: Copy, T: Copy, U: Copy>(
    __args: Ptr<TryCSEClosure<T, U>>,
    __args_2: Ptr<_Args1>,
) -> Ptr<T>
where
    KnownNodeAspects: FindExpressionWithArgs<U, _Args1, T, Ptr<_Args1>>,
{
    __args.call_3::<_Args1>(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_cse_closure_2<_Args1: Copy, _Args2: Copy, T: Copy, const N: usize>(
    __args: Ptr<TryCSEClosure<T, array<Ptr<ValueNode>, N>>>,
    __args_2: Ptr<_Args1>,
    __args_3: Ptr<_Args2>,
) -> Ptr<T>
where
    KnownNodeAspects: FindExpressionWith2Args<N, _Args1, _Args2, T, Ptr<_Args1>, Ptr<_Args2>>,
{
    __args.call_2::<_Args1, _Args2>(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_cse_closure<T: Copy, U: Copy, const N: u16>(__args: Ptr<TryCSEClosure<T, U>>) -> Ptr<T>
where
    KnownNodeAspects: FindExpression<U, T, N>,
{
    __args.call::<N>()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_flush_nodes_to_block_closure<T: Copy>(
    __args: Ptr<FlushNodesToBlockClosure<T>>,
    __args_2: pair<i32, Ptr<Node>>,
    __args_3: pair<i32, Ptr<Node>>,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_get_keyword_values_from_locale_closure<T: Copy>(
    ret: Ptr<string>,
    __args: Ptr<GetKeywordValuesFromLocaleClosure<T>>,
    __args_2: Ptr<i8>,
) {
    __args.call(ret, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_cpu_profile(
    __args: impl Fn(unique_ptr<CpuProfile, default_delete<CpuProfile>>) -> bool + Copy,
    __args_2: unique_ptr<CpuProfile, default_delete<CpuProfile>>,
) -> bool {
    __args(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_for_each_operand_closure_bytecode_operand_names_operand<
    T: Copy,
    U: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: u8,
    const N2_2: u8,
>(
    __args: Ptr<ForEachOperandClosure<T>>,
    __args_2: integral_constant<U>,
    __args_3: integral_constant<U>,
) where
    ForEachOperandClosure<T>: CallWith2Ops<U, integral_constant<U>, N, M, K, L, N2, N2_2>,
{
    <ForEachOperandClosure<T> as CallWith2Ops<U, integral_constant<U>, N, M, K, L, N2, N2_2>>::call(
        &__args, __args_2, __args_3,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_for_each_operand_closure<T: Copy, U: Copy, const N: i32>(
    __args: Ptr<ForEachOperandClosure<T>>,
    __args_2: integral_constant<U>,
) where
    ForEachOperandClosure<T>: CallWithOps<U, integral_constant<U>, N>,
{
    <ForEachOperandClosure<T> as CallWithOps<U, integral_constant<U>, N>>::call(&__args, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_for_each_operand_closure_for_each_operand_closure<
    T: Copy,
    U: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
>(
    __args: Ptr<ForEachOperandClosure<T>>,
    __args_2: integral_constant<U>,
    __args_3: integral_constant<U>,
    __args_4: integral_constant<U>,
) where
    ForEachOperandClosure<T>: CallWith3Ops<U, integral_constant<U>, N, M, K, L, N2, N2_2, N2_3, N2_4>,
{
    <ForEachOperandClosure<T> as CallWith3Ops<U, integral_constant<U>, N, M, K, L, N2, N2_2, N2_3, N2_4>>::call(
        &__args, __args_2, __args_3, __args_4,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_for_each_operand_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_2<
    T: Copy,
>(
    __args: Ptr<ForEachOperandClosure<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    __args_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    __args_5: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
) where
    ForEachOperandClosure<T>: CallWith4Ops,
{
    <ForEachOperandClosure<T> as CallWith4Ops>::call(&__args, __args_2, __args_3, __args_4, __args_5);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_for_each_operand_closure_bytecode_operand_names_operand_for_each_operand_closure<
    T: Copy,
    U: Copy,
    const N: u8,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
>(
    __args: Ptr<ForEachOperandClosure<T>>,
    __args_2: integral_constant<U>,
    __args_3: integral_constant<U>,
    __args_4: integral_constant<U>,
    __args_5: integral_constant<U>,
    __args_6: integral_constant<U>,
    __args_7: integral_constant<U>,
) where
    ForEachOperandClosure<T>: CallWith6Ops<U, integral_constant<U>, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>,
{
    <ForEachOperandClosure<T> as CallWith6Ops<U, integral_constant<U>, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>>::call(
        &__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_for_each_operand_closure_bytecode_operand_names_operand_bytecode_operand_names_operand<
    T: Copy,
    U: Copy,
    const N: u8,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
>(
    __args: Ptr<ForEachOperandClosure<T>>,
    __args_2: integral_constant<U>,
    __args_3: integral_constant<U>,
    __args_4: integral_constant<U>,
    __args_5: integral_constant<U>,
    __args_6: integral_constant<U>,
    __args_7: integral_constant<U>,
    __args_8: integral_constant<U>,
) where
    ForEachOperandClosure<T>: CallWith7Ops<U, integral_constant<U>, N, M, K, L, N2, N2_2, N2_3, N2_4>,
{
    <ForEachOperandClosure<T> as CallWith7Ops<U, integral_constant<U>, N, M, K, L, N2, N2_2, N2_3, N2_4>>::call(
        &__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_for_each_operand_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_3<
    T: Copy,
>(
    __args: Ptr<ForEachOperandClosure<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_13: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_14: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_15: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_16: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_17: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_18: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_19: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_20: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_21: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
) where
    ForEachOperandClosure<T>: CallWith20Ops,
{
    <ForEachOperandClosure<T> as CallWith20Ops>::call(
        &__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_for_each_operand_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_4<
    T: Copy,
>(
    __args: Ptr<ForEachOperandClosure<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_13: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
) where
    ForEachOperandClosure<T>: CallWith12Ops,
{
    <ForEachOperandClosure<T> as CallWith12Ops>::call(
        &__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand_get_argument_values_as_tuple_closure<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
>(
    __args: Ptr<GetArgumentValuesAsTupleClosure<T>>,
    __args_2: integral_constant<U>,
    __args_3: integral_constant<U>,
) -> V
where
    V: iterator::New<W, Ptr<Label>, W, Ptr<Label>>,
{
    __args.call_with_2_ops::<_, V, W, N, M, K, L, N2, N2_2>(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_get_argument_values_as_tuple_closure<
    T: Copy,
    U: Copy,
    V: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
>(
    __args: Ptr<GetArgumentValuesAsTupleClosure<T>>,
    __args_2: integral_constant<U>,
) -> V
where
    GetArgumentValuesAsTupleClosure<T>: CallWithOps_2<U, V, integral_constant<U>, N, M, K>,
{
    <GetArgumentValuesAsTupleClosure<T> as CallWithOps_2<U, V, integral_constant<U>, N, M, K>>::call(&__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand_get_argument_values_as_tuple_closure_2<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
>(
    __args: Ptr<GetArgumentValuesAsTupleClosure<T>>,
    __args_2: integral_constant<U>,
    __args_3: integral_constant<U>,
) -> V
where
    V: iterator::New<u16, W, u16, W>,
{
    __args.call_with_2_ops_bytecode_operand_names_operand::<_, V, W, N, M, K, L>(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_get_argument_values_as_tuple_closure_get_argument_values_as_tuple_closure<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    const N: u8,
    const M: u8,
    const K: u8,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
>(
    __args: Ptr<GetArgumentValuesAsTupleClosure<T>>,
    __args_2: integral_constant<U>,
    __args_3: integral_constant<U>,
    __args_4: integral_constant<U>,
) -> tuple<V, W, Ptr<Label>> {
    __args.call_with_3_ops::<_, V, W, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>(__args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand_bytecode_operand_names_operand<
    T: Copy,
    U: Copy,
    V: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
>(
    __args: Ptr<GetArgumentValuesAsTupleClosure<T>>,
    __args_2: integral_constant<U>,
    __args_3: integral_constant<U>,
    __args_4: integral_constant<U>,
    __args_5: integral_constant<U>,
    __args_6: integral_constant<U>,
    __args_7: integral_constant<U>,
    __args_8: integral_constant<U>,
) -> tuple_7<i16, i16, u16, V, i32, Ptr<Label>, Ptr<Label>> {
    __args.call_with_7_ops::<_, V, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>(
        __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move<T: Copy>(
    __args: Ptr<RawMatchClosure_36<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
) -> TupleStandardCharacterSetU32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_move<T: Copy>(
    __args: Ptr<RawMatchClosure_52<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
) -> TupleI16I32U16 {
    __args.call(__args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_move_2<
    T: Copy,
>(
    __args: Ptr<RawMatchClosure_53<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
    __args_8: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
) -> TupleI16U32 {
    __args.call(__args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_move_3<
    T: Copy,
>(
    __args: Ptr<RawMatchClosure_54<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
) -> TupleI16I32Str {
    __args.call(__args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_move_4<
    T: Copy,
>(
    __args: Ptr<RawMatchClosure_55<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    __args_8: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
) -> TupleI16Str {
    __args.call(__args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_move_5<
    T: Copy,
>(
    __args: Ptr<RawMatchClosure_56<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
    __args_8: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
) -> TupleI16U16U32 {
    __args.call(__args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_raw_match_closure<T: Copy>(
    __args: Ptr<RawMatchClosure_37<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    __args_13: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
) -> TupleI16U32U32 {
    __args.call(
        __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_bytecode_operand_names_operand<T: Copy>(
    __args: Ptr<RawMatchClosure_38<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_13: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_14: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_15: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_16: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_17: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_18: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_19: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_20: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    __args_21: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
) -> TupleI32<i16, Ptr<u8>, u32> {
    __args.call(
        __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure<T: Copy>(
    __args: Ptr<RawMatchClosure_39<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
) -> tuple_1_4 {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_2<T: Copy>(
    __args: Ptr<RawMatchClosure<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandPushRegister>,
    __args_3: integral_constant<BytecodeOperandNamesOperandPushRegister>,
) -> TupleU16StackCheckFlag {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_3<T: Copy>(
    __args: Ptr<RawMatchClosure_2<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSetRegister>,
    __args_3: integral_constant<BytecodeOperandNamesOperandSetRegister>,
) -> TupleU16I32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_4<T: Copy>(
    __args: Ptr<RawMatchClosure_3<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandClearRegisters>,
    __args_3: integral_constant<BytecodeOperandNamesOperandClearRegisters>,
) -> TupleU16U16 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_5<T: Copy>(
    __args: Ptr<RawMatchClosure_4<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
    __args_3: integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
) -> TupleU16I16 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_6<T: Copy>(
    __args: Ptr<RawMatchClosure_5<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
    __args_3: integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
) -> TupleU16I16 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_2<T: Copy>(
    __args: Ptr<RawMatchClosure_40<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
) -> TupleU16 {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_3<T: Copy>(
    __args: Ptr<RawMatchClosure_41<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
) -> TupleU16 {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_4<T: Copy>(
    __args: Ptr<RawMatchClosure_42<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
) -> TupleU16 {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_5<T: Copy>(
    __args: Ptr<RawMatchClosure_43<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandBacktrack>,
) -> TupleI16 {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_6<T: Copy>(
    __args: Ptr<RawMatchClosure_44<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandPopRegister>,
) -> TupleU16 {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_7<T: Copy>(
    __args: Ptr<RawMatchClosure_45<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
) -> TupleI16 {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_8<T: Copy>(
    __args: Ptr<RawMatchClosure_46<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandGoTo>,
) -> tuple_1_4 {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_7<T: Copy>(
    __args: Ptr<RawMatchClosure_6<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
    __args_3: integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
) -> crate::src::copies::lib::tuple::TupleI16U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_9<T: Copy>(
    __args: Ptr<RawMatchClosure_47<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
) -> tuple_1_4 {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_raw_match_closure<T: Copy>(
    __args: Ptr<RawMatchClosure_7<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
    __args_3: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
    __args_4: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
) -> tuple<i16, i32, u32> {
    __args.call(__args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_10<T: Copy>(
    __args: Ptr<RawMatchClosure_48<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
) -> TupleI16 {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_raw_match_closure_2<T: Copy>(
    __args: Ptr<RawMatchClosure_8<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
    __args_3: integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
    __args_4: integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
) -> tuple<i16, i32, u32> {
    __args.call(__args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_11<T: Copy>(
    __args: Ptr<RawMatchClosure_49<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
) -> TupleI16 {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_raw_match_closure_3<T: Copy>(
    __args: Ptr<RawMatchClosure_9<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
    __args_3: integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
    __args_4: integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
) -> tuple<i16, i32, u32> {
    __args.call(__args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_12<T: Copy>(
    __args: Ptr<RawMatchClosure_50<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
) -> TupleI16 {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_8<T: Copy>(
    __args: Ptr<RawMatchClosure_10<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
) -> TupleU32U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_9<T: Copy>(
    __args: Ptr<RawMatchClosure_11<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
) -> TupleU16U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_10<T: Copy>(
    __args: Ptr<RawMatchClosure_12<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
) -> TupleU32U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_11<T: Copy>(
    __args: Ptr<RawMatchClosure_13<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
) -> TupleU16U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_raw_match_closure_4<T: Copy>(
    __args: Ptr<RawMatchClosure_14<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
    __args_3: integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
    __args_4: integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
) -> tuple<u32, u32, u32> {
    __args.call(__args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_raw_match_closure_5<T: Copy>(
    __args: Ptr<RawMatchClosure_15<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
    __args_4: integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
) -> tuple<u16, u32, u32> {
    __args.call(__args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_raw_match_closure_6<T: Copy>(
    __args: Ptr<RawMatchClosure_16<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
    __args_3: integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
    __args_4: integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
) -> tuple<u32, u32, u32> {
    __args.call(__args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_raw_match_closure_7<T: Copy>(
    __args: Ptr<RawMatchClosure_17<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
    __args_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
) -> tuple<u16, u32, u32> {
    __args.call(__args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand<T: Copy>(
    __args: Ptr<RawMatchClosure_18<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    __args_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    __args_5: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
) -> tuple_4<u16, u16, u16, u32> {
    __args.call(__args_2, __args_3, __args_4, __args_5)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_raw_match_closure_8<T: Copy>(
    __args: Ptr<RawMatchClosure_19<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
    __args_4: integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
) -> tuple<u16, u16, u32> {
    __args.call(__args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_raw_match_closure_9<T: Copy>(
    __args: Ptr<RawMatchClosure_20<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
    __args_4: integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
) -> tuple<u16, u16, u32> {
    __args.call(__args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_12<T: Copy>(
    __args: Ptr<RawMatchClosure_21<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
) -> TupleU32<Ptr<u8>> {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_13<T: Copy>(
    __args: Ptr<RawMatchClosure_22<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
) -> TupleU16U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_14<T: Copy>(
    __args: Ptr<RawMatchClosure_23<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
) -> TupleU16U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_raw_match_closure_10<T: Copy>(
    __args: Ptr<RawMatchClosure_24<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
    __args_3: integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
    __args_4: integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
) -> tuple<u16, i32, u32> {
    __args.call(__args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_raw_match_closure_11<T: Copy>(
    __args: Ptr<RawMatchClosure_25<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
    __args_3: integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
    __args_4: integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
) -> tuple<u16, i32, u32> {
    __args.call(__args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_15<T: Copy>(
    __args: Ptr<RawMatchClosure_26<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
    __args_3: integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
) -> TupleU16U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_16<T: Copy>(
    __args: Ptr<RawMatchClosure_27<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
) -> TupleU16U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_17<T: Copy>(
    __args: Ptr<RawMatchClosure_28<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
) -> TupleU16U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_18<T: Copy>(
    __args: Ptr<RawMatchClosure_29<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
) -> TupleU16U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_19<T: Copy>(
    __args: Ptr<RawMatchClosure_30<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
) -> TupleU16U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_20<T: Copy>(
    __args: Ptr<RawMatchClosure_31<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
) -> TupleU16U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_21<T: Copy>(
    __args: Ptr<RawMatchClosure_32<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
) -> TupleU16U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_22<T: Copy>(
    __args: Ptr<RawMatchClosure_33<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
) -> crate::src::copies::lib::tuple::TupleI16U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_23<T: Copy>(
    __args: Ptr<RawMatchClosure_34<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
) -> crate::src::copies::lib::tuple::TupleI16U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_13<T: Copy>(
    __args: Ptr<RawMatchClosure_51<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
) -> TupleI16 {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_raw_match_closure_bytecode_operand_names_operand_move_24<T: Copy>(
    __args: Ptr<RawMatchClosure_35<T>>,
    __args_2: integral_constant<BytecodeOperandNamesOperandCheckPosition>,
    __args_3: integral_constant<BytecodeOperandNamesOperandCheckPosition>,
) -> crate::src::copies::lib::tuple::TupleI16U32 {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __invoke_name_overloads_closure(
    __args: Ptr<NameOverloadsClosure>,
    __args_2: Ptr<ExternMacro>,
    __args_3: Ptr<ExternMacro>,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_value_type(__args: impl Fn(ValueType) -> bool + Copy, __args_2: ValueType) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_u32(
    __args: impl Fn(pair<u32, u32>, pair<u32, u32>) -> bool + Copy,
    __args_2: pair<u32, u32>,
    __args_3: pair<u32, i32>,
) -> bool {
    __args(__args_2, pair::<u32, u32>::from_pair_copy(__args_3))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_decode_export_section_closure(
    __args: Ptr<DecodeExportSectionClosure>,
    __args_2: WasmExport,
    __args_3: WasmExport,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_stable_sort_closure<T: Copy>(
    __args: Ptr<StableSortClosure<T>>,
    __args_2: Ptr<Ptr<Tree>>,
    __args_3: Ptr<Ptr<Tree>>,
) -> bool
where
    StableSortClosure<T>: CallWithValueAndValue,
{
    <StableSortClosure<T> as CallWithValueAndValue>::call(&__args, __args_2, __args_3)
}

#[cfg(feature = "fuzzers")]
#[inline]
pub unsafe fn __invoke_print_i32_closure<T: Copy, U: Copy>(__args: Ptr<PrintI32Closure>, __args_2: T)
where
    PrintI32Closure: CallWithValAndVal<T, Ptr<U>>,
{
    <PrintI32Closure as CallWithValAndVal<T, Ptr<U>>>::call(&__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_closure_6(__args: impl Fn(i32) -> bool + Copy, __args_2: i32) -> bool { __args(__args_2) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_memory_range(__args: impl Fn(MemoryRange) -> bool + Copy, __args_2: MemoryRange) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_i8(__args: impl Fn(u8) -> bool + Copy, __args_2: i8) -> bool { __args(__args_2 as u8) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_allocation_closure<T: Copy>(
    __args: Ptr<TestAllocationClosure<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: CheckCounts + VerifyHeap,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_simple_add_closure<T: Copy>(
    __args: Ptr<TestSimpleAddClosure<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: CheckCounts + CheckKeyAbsent + Add + CheckDataAtKey,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_simple_update_closure<T: Copy>(
    __args: Ptr<TestSimpleUpdateClosure<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: Add + UpdateByKey + CheckDataAtKey + CheckCounts,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_simple_delete_closure<T: Copy>(
    __args: Ptr<TestSimpleDeleteClosure<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: Add + DeleteByKey + CheckKeyAbsent + CheckDataAtKey + CheckCounts,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_add_at_boundaries_closure<T: Copy>(
    __args: Ptr<TestAddAtBoundariesClosure<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: CheckCounts + Add + CheckDataAtKey,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_update_at_boundaries_closure<T: Copy>(
    __args: Ptr<TestUpdateAtBoundariesClosure<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: CheckCounts + Add + UpdateByKey + CheckDataAtKey,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_delete_at_boundaries_closure<T: Copy>(
    __args: Ptr<TestDeleteAtBoundariesClosure<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: CheckCounts + Add + DeleteByKey + CheckKeyAbsent,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_overwrite_present_at_boundaries_closure<T: Copy>(
    __args: Ptr<TestOverwritePresentAtBoundariesClosure<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: CheckCounts + Add + CheckDataAtKey,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_empty_closure<T: Copy>(
    __args: Ptr<SharedSwissTableTestsTestEmptyClosure<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: CheckKeyAbsent,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_empty_closure_2<T: Copy>(
    __args: Ptr<SharedSwissTableTestsTestEmptyClosure_2<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: Add + CheckDataAtKey + CheckCounts,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_empty_closure_3<T: Copy>(
    __args: Ptr<SharedSwissTableTestsTestEmptyClosure_3<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: CheckEnumerationOrder,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_empty_closure_4<T: Copy>(
    __args: Ptr<SharedSwissTableTestsTestEmptyClosure_4<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: RehashInplace + CheckCounts + VerifyHeap,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_empty_closure_5<T: Copy>(
    __args: Ptr<SharedSwissTableTestsTestEmptyClosure_5<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: Shrink + CheckCounts + VerifyHeap,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_resize1_closure<T: Copy>(__args: Ptr<TestResize1Closure<T>>, __args_2: Ptr<TestSequence<T>>)
where
    TestSequence<T>: Add + DeleteByKey + CheckCounts + CheckDataAtKey + VerifyHeap,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_resize2_closure<T: Copy>(__args: Ptr<TestResize2Closure<T>>, __args_2: Ptr<TestSequence<T>>)
where
    TestSequence<T>: Add + CheckCounts,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_at_full_capacity_closure<T: Copy>(
    __args: Ptr<TestAtFullCapacityClosure<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: Add + CheckCounts + CheckDataAtKey + CheckEnumerationOrder + CheckKeyAbsent,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_same_h2_closure<T: Copy>(__args: Ptr<TestSameH2Closure<T>>, __args_2: Ptr<TestSequence<T>>)
where
    TestSequence<T>: Add + CheckDataAtKey + DeleteByKey + CheckHasKey + CheckKeyAbsent,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_re_add_same_key_closure<T: Copy>(
    __args: Ptr<TestReAddSameKeyClosure<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: Add + DeleteByKey + CheckDataAtKey + CheckEnumerationOrder,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_beyond_initial_group_closure<T: Copy>(
    __args: Ptr<TestBeyondInitialGroupClosure<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: Add + CheckDataAtKey + DeleteByKey,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_rehash_inplace_closure<T: Copy>(
    __args: Ptr<TestRehashInplaceClosure<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: Add + DeleteByKey + CheckCounts + RehashInplace + CheckDataAtKey + CheckEnumerationOrder,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_shrink_closure<T: Copy>(__args: Ptr<TestShrinkClosure<T>>, __args_2: Ptr<TestSequence<T>>)
where
    TestSequence<T>: Add + Shrink + CheckDataAtKey + CheckEnumerationOrder + CheckCounts + VerifyHeap,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_shrink_to_initial_closure<T: Copy>(
    __args: Ptr<TestShrinkToInitialClosure<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: Shrink + CheckCounts,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_shrink_on_delete_closure<T: Copy>(
    __args: Ptr<TestShrinkOnDeleteClosure<T>>,
    __args_2: Ptr<TestSequence<T>>,
) where
    TestSequence<T>: Add + DeleteByKey + CheckCounts,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_float32(__args: impl Fn(Float32) -> bool + Copy, __args_2: Float32) -> bool { __args(__args_2) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_simd128(__args: impl Fn(Simd128) -> bool + Copy, __args_2: Simd128) -> bool { __args(__args_2) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_value_type_closure<T: Copy, U: Copy>(__args: Ptr<ValueTypeClosure>, __args_2: T) -> ValueType
where
    ValueTypeClosure: CallWithNumType_2<T, U>,
{
    <ValueTypeClosure as CallWithNumType_2<T, U>>::call(&__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_print_closure<T: Copy>(__args: Ptr<ValTypePrintClosure>, __args_2: Ptr<T>)
where
    ValTypePrintClosure: CallWithNumType<T>,
{
    <ValTypePrintClosure as CallWithNumType<T>>::call(&__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_print_closure_2<T: Copy>(__args: Ptr<FieldTypePrintClosure>, __args_2: Ptr<T>)
where
    Ptr<ostream>: OpShlNumType<T>,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_print_function_type_closure<T: Copy>(__args: Ptr<PrintFunctionTypeClosure>, __args_2: Ptr<T>)
where
    Ptr<ostream>: type_canonicalization_fuzztest::OpShl<T>,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ref_type_kind_closure<T: Copy>(__args: Ptr<RefTypeKindClosure>, __args_2: Ptr<T>) -> RefTypeKind
where
    T: type_canonicalization_fuzztest::RefTypeKind,
{
    __args.call(__args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_fixup_closure<T: Copy>(__args: Ptr<SubTypeFixupClosure>, __args_2: Ptr<T>)
where
    SubTypeFixupClosure: CallWithArrayTypeMut_3<T>,
{
    <SubTypeFixupClosure as CallWithArrayTypeMut_3<T>>::call(&__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_fixup_closure_2<T: Copy>(__args: Ptr<SubTypeFixupClosure_2>, __args_2: Ptr<T>)
where
    SubTypeFixupClosure_2: CallWithArrayTypeMut_2<T>,
{
    <SubTypeFixupClosure_2 as CallWithArrayTypeMut_2<T>>::call(&__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_canonicalize_indexes_closure<T: Copy>(__args: Ptr<CanonicalizeIndexesClosure>, __args_2: Ptr<T>)
where
    CanonicalizeIndexesClosure: CallWithArrayTypeMut<T>,
{
    <CanonicalizeIndexesClosure as CallWithArrayTypeMut<T>>::call(&__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_build_type_closure<T: Copy>(__args: Ptr<BuildTypeClosure>, __args_2: Ptr<T>)
where
    BuildTypeClosure: CallWithArrayType<T>,
{
    <BuildTypeClosure as CallWithArrayType<T>>::call(&__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_closure_8(__args: impl Fn() + Copy) { __args(); }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_init_closure_ref_ref<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>(
    ret: Ptr<tuple_4<T, U, V, W>>,
    __args: Ptr<AggregateOfImplInitClosure<X, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2>>,
    __args_2: Ptr<Y>,
    __args_3: Ptr<Z>,
    __args_4: Ptr<T2>,
    __args_5: Ptr<T2_2>,
) where
    AggregateOfImplInitClosure<X, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2>:
        CallWith4Inner<T, U, V, W, Y, Z, T2, T2_2>,
{
    <AggregateOfImplInitClosure<X, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2> as CallWith4Inner<
        T,
        U,
        V,
        W,
        Y,
        Z,
        T2,
        T2_2,
    >>::call(&__args, ret, __args_2, __args_3, __args_4, __args_5);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_init_closure_init_closure<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    const N: i32,
    X: Copy,
    Y: Copy,
    Z: Copy,
>(
    ret: Ptr<tuple<T, U, V>>,
    __args: Ptr<AggregateOfImplInitClosure_3<W, N, X, Y, Z>>,
    __args_2: Ptr<X>,
    __args_3: Ptr<Y>,
    __args_4: Ptr<Z>,
) where
    AggregateOfImplInitClosure_3<W, N, X, Y, Z>: CallWith3InnerPatternNode<T, U, V, X, Y, Z>,
{
    <AggregateOfImplInitClosure_3<W, N, X, Y, Z> as CallWith3InnerPatternNode<T, U, V, X, Y, Z>>::call(
        &__args, ret, __args_2, __args_3, __args_4,
    );
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_init_closure_ref_init_closure<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy>(
    ret: Ptr<T>,
    __args: Ptr<AggregateOfImplInitClosure_2<U, N, V, W>>,
    __args_2: Ptr<V>,
    __args_3: Ptr<W>,
) where
    AggregateOfImplInitClosure_2<U, N, V, W>: CallWith2Inner<T, V, W>,
{
    <AggregateOfImplInitClosure_2<U, N, V, W> as CallWith2Inner<T, V, W>>::call(&__args, ret, __args_2, __args_3);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_init_closure_2<T: Copy, U: Copy, const N: i32, V: Copy>(
    ret: Ptr<T>,
    __args: Ptr<AggregateOfImplInitClosure_4<U, N, V>>,
    __args_2: Ptr<V>,
) where
    AggregateOfImplInitClosure_4<U, N, V>: CallWithInnerModule<T, V>,
{
    <AggregateOfImplInitClosure_4<U, N, V> as CallWithInnerModule<T, V>>::call(&__args, ret, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_init_closure_4<T: Copy, const N: i32, U: Copy, V: Copy>(
    __args: Ptr<AggregateOfImplInitClosure_4<T, N, U>>,
    __args_2: Ptr<U>,
) -> V
where
    AggregateOfImplInitClosure_4<T, N, U>: CallWithInnerI32<U, V>,
{
    <AggregateOfImplInitClosure_4<T, N, U> as CallWithInnerI32<U, V>>::call(&__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_init_closure_arbitrary_impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy>(
    __args: Ptr<AggregateOfImplInitClosure<T, N, U, V, V, ArbitraryImpl<W>>>,
    __args_2: Ptr<U>,
    __args_3: Ptr<V>,
    __args_4: Ptr<V>,
    __args_5: Ptr<ArbitraryImpl<W>>,
) -> X
where
    AggregateOfImplInitClosure<T, N, U, V, V, ArbitraryImpl<W>>: CallWith4InnerI32<U, V, W, X>,
{
    <AggregateOfImplInitClosure<T, N, U, V, V, ArbitraryImpl<W>> as CallWith4InnerI32<U, V, W, X>>::call(
        &__args, __args_2, __args_3, __args_4, __args_5,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_init_closure_ref_init_closure_2<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: Ptr<AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::Yes as i32 }, U, V>>,
    __args_2: Ptr<U>,
    __args_3: Ptr<V>,
) -> W
where
    AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::Yes as i32 }, U, V>:
        CallWith2InnerDriverActionKind<U, V, W>,
{
    <AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::Yes as i32 }, U, V> as CallWith2InnerDriverActionKind<
        U,
        V,
        W,
    >>::call(&__args, __args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_node_count_closure<T: Copy>(__args: Ptr<NodeCountClosure>, __args_2: T) -> usize {
    __args.call(__args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_init_closure_5<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: Ptr<ReversibleMapImplInitClosure<T, U, V>>,
    __args_2: Ptr<V>,
) -> W
where
    ReversibleMapImplInitClosure<T, U, V>: CallWithInnerU32<V, W>,
{
    <ReversibleMapImplInitClosure<T, U, V> as CallWithInnerU32<V, W>>::call(&__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_init_closure_3<T: Copy, U: Copy, V: Copy>(
    ret: Ptr<T>,
    __args: Ptr<MapImplInitClosure<U, V>>,
    __args_2: Ptr<V>,
) where
    MapImplInitClosure<U, V>: CallWithInnerString<T, V>,
{
    <MapImplInitClosure<U, V> as CallWithInnerString<T, V>>::call(&__args, ret, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_init_closure<T: Copy, U: Copy, V: Copy>(
    __args: Ptr<MapImplInitClosure<T, U>>,
    __args_2: Ptr<U>,
) -> V
where
    MapImplInitClosure<T, U>: CallWithInner<U, V>,
{
    <MapImplInitClosure<T, U> as CallWithInner<U, V>>::call(&__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_init_closure_init_closure_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    __args: Ptr<MapImplInitClosure_2<ConstructorOfClosure<T, U, V, W>, U, V, W>>,
    __args_2: Ptr<U>,
    __args_3: Ptr<V>,
    __args_4: Ptr<W>,
) -> tuple<X, Y, Z>
where
    MapImplInitClosure_2<ConstructorOfClosure<T, U, V, W>, U, V, W>: CallWith3Inner<U, V, W, X, Y, Z>,
{
    <MapImplInitClosure_2<ConstructorOfClosure<T, U, V, W>, U, V, W> as CallWith3Inner<U, V, W, X, Y, Z>>::call(
        &__args, __args_2, __args_3, __args_4,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_closure_ref_ref<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __args: Ptr<FixtureDriverTestClosure<T, tuple_4<U, V, W, X>>>,
    __args_2: Ptr<U>,
    __args_3: Ptr<V>,
    __args_4: Ptr<W>,
    __args_5: Ptr<X>,
) where
    FixtureDriverTestClosure<T, tuple_4<U, V, W, X>>: CallWith4ArgsAndArgs<U, V, W, X, Ptr<U>, Ptr<V>, Ptr<W>, Ptr<X>>,
{
    <FixtureDriverTestClosure<T, tuple_4<U, V, W, X>> as CallWith4ArgsAndArgs<
        U,
        V,
        W,
        X,
        Ptr<U>,
        Ptr<V>,
        Ptr<W>,
        Ptr<X>,
    >>::call(&__args, __args_2, __args_3, __args_4, __args_5);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_closure_test_closure<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: Ptr<FixtureDriverTestClosure<T, tuple<U, V, W>>>,
    __args_2: Ptr<U>,
    __args_3: Ptr<V>,
    __args_4: Ptr<W>,
) where
    FixtureDriverTestClosure<T, tuple<U, V, W>>: CallWith3Args<U, V, W, Ptr<U>, Ptr<V>, Ptr<W>>,
{
    <FixtureDriverTestClosure<T, tuple<U, V, W>> as CallWith3Args<U, V, W, Ptr<U>, Ptr<V>, Ptr<W>>>::call(
        &__args, __args_2, __args_3, __args_4,
    );
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_closure<T: Copy, U: Copy, V: Copy>(
    __args: Ptr<FixtureDriverTestClosure<T, U>>,
    __args_2: Ptr<V>,
) where
    FixtureDriverTestClosure<T, U>: CallWithArgsString<V, Ptr<V>>,
{
    <FixtureDriverTestClosure<T, U> as CallWithArgsString<V, Ptr<V>>>::call(&__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_closure_ref_test_closure<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: Ptr<FixtureDriverTestClosure<T, U>>,
    __args_2: Ptr<V>,
    __args_3: Ptr<W>,
) where
    FixtureDriverTestClosure<T, U>: CallWith2ArgsI32<V, W, Ptr<V>, Ptr<W>>,
{
    <FixtureDriverTestClosure<T, U> as CallWith2ArgsI32<V, W, Ptr<V>, Ptr<W>>>::call(&__args, __args_2, __args_3);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_closure_ref_test_closure_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __args: Ptr<FixtureDriverTestClosure_2<Option<unsafe fn(T, U)>, V>>,
    __args_2: Ptr<W>,
    __args_3: Ptr<X>,
) where
    FixtureDriverTestClosure_2<Option<unsafe fn(T, U)>, V>: CallWith2ArgsString<W, X, Ptr<W>, Ptr<X>>,
{
    <FixtureDriverTestClosure_2<Option<unsafe fn(T, U)>, V> as CallWith2ArgsString<W, X, Ptr<W>, Ptr<X>>>::call(
        &__args, __args_2, __args_3,
    );
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_from_corpus_closure_i32<T: Copy, U: Copy, V: Copy>(
    ret: Ptr<IRObject>,
    __args: Ptr<FromCorpusClosure<T>>,
    __args_2: Ptr<i32>,
    __args_3: Ptr<i32>,
    __args_4: Ptr<U>,
    __args_5: Ptr<V>,
) where
    FromCorpusClosure<T>: CallWith4Elem<U, V>,
{
    <FromCorpusClosure<T> as CallWith4Elem<U, V>>::call(&__args, ret, __args_2, __args_3, __args_4, __args_5);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_from_corpus_closure_from_corpus_closure<T: Copy, U: Copy>(
    ret: Ptr<IRObject>,
    __args: Ptr<FromCorpusClosure<T>>,
    __args_2: Ptr<U>,
) where
    FromCorpusClosure<T>: CallWithElem<U>,
{
    <FromCorpusClosure<T> as CallWithElem<U>>::call(&__args, ret, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_from_corpus_closure<T: Copy, U: Copy, V: Copy>(
    ret: Ptr<IRObject>,
    __args: Ptr<FromCorpusClosure<T>>,
    __args_2: Ptr<U>,
    __args_3: Ptr<V>,
) where
    FromCorpusClosure<T>: CallWith2Elem<U, V>,
{
    <FromCorpusClosure<T> as CallWith2Elem<U, V>>::call(&__args, ret, __args_2, __args_3);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_to_corpus_closure<T: Copy, U: Copy, V: Copy>(
    ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
    __args: Ptr<IRObjectToCorpusClosure<T>>,
    __args_2: Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
    __args_3: Ptr<V>,
) where
    IRObjectToCorpusClosure<T>:
        CallWith2Part<T, U, V, optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
{
    <IRObjectToCorpusClosure<T> as CallWith2Part<
        T,
        U,
        V,
        optional<U, __optional_move_base<U, __optional_destruct_base<U>>>,
    >>::call(&__args, ret, __args_2, __args_3);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_print_corpus_value_closure<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy>(
    __args: Ptr<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, U, V, W>, U>>,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_print_corpus_value_closure_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    __args: Ptr<
        AggregatePrinterPrintCorpusValueClosureNo<
            AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, U, V, W, X, Y>,
            U,
            V,
            W,
            X,
        >,
    >,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_print_corpus_value_closure_2<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy>(
    __args: Ptr<AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, U, V, W, X>, U, V>>,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_print_corpus_value_closure_4<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    __args: Ptr<
        AggregatePrinterPrintCorpusValueClosureNo_2<
            AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, U, V, W, X, Y, Z>,
            U,
            V,
            W,
        >,
    >,
    __args_2: FormatRawSink,
    __args_3: usize,
    __args_4: string_view,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[cfg(feature = "benchmarks")]
#[inline]
pub unsafe fn __invoke_add_negated_powers_closure<T: Copy>(__args: Ptr<AddNegatedPowersClosure<T>>, __args_2: Ptr<T>)
where
    AddNegatedPowersClosure<T>: CallWithI32<T>,
{
    <AddNegatedPowersClosure<T> as CallWithI32<T>>::call(&__args, __args_2);
}

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn __invoke_run_closure(
    __args: Ptr<TestSuiteRunClosure>,
    __args_2: Ptr<TestInfo>,
    __args_3: Ptr<TestInfo>,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_elements_kind(__args: impl Fn(ElementsKind) -> bool + Copy, __args_2: ElementsKind) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_find_generic_closure<_Args1: Copy, T: Copy, U: Copy, V: Copy>(
    __args: Ptr<FindGenericClosure<T, U>>,
    __args_2: V,
) -> bool
where
    FindGenericClosure<T, U>: CallWithVal<V, _Args1>,
{
    <FindGenericClosure<T, U> as CallWithVal<V, _Args1>>::call(&__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_find_generic_closure_ref<T: Copy, U: Copy>(
    __args: Ptr<FindGenericClosure<Ptr<Ptr<T>>, Ptr<U>>>,
    __args_2: Ptr<T>,
) -> bool {
    __args.call_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke_find_generic_closure_2<T: Copy, U: Copy>(
    __args: Ptr<FindGenericClosure<Ptr<Ptr<T>>, Ptr<U>>>,
    __args_2: Ptr<T>,
) -> bool {
    __args.call_2(__args_2)
}

#[cfg(feature = "tests")]
#[inline]
pub unsafe fn __invoke_handle_replacement_field_closure<T: Copy>(
    __args: Ptr<HandleReplacementFieldClosure>,
    __args_2: T,
) where
    HandleReplacementFieldClosure: CallWithArg<T>,
{
    <HandleReplacementFieldClosure as CallWithArg<T>>::call(&__args, __args_2);
}

#[cfg(feature = "tests")]
#[inline]
pub unsafe fn __invoke_substitute_arg_id_closure<T: Copy>(__args: Ptr<SubstituteArgIdClosure>, __args_2: T) -> u32 {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_make_from_tuple_closure_ref<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: Ptr<MakeFromTupleClosure<T, Ptr<U>>>,
    __args_2: V,
    __args_3: W,
    __args_4: W,
) -> T
where
    MakeFromTupleClosure<T, Ptr<U>>: CallWith3ArgsAndArgs<V, W, T, Ptr<V>, Ptr<W>>,
{
    <MakeFromTupleClosure<T, Ptr<U>> as CallWith3ArgsAndArgs<V, W, T, Ptr<V>, Ptr<W>>>::call(
        &__args, __args_2, __args_3, __args_4,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_make_from_tuple_closure_make_from_tuple_closure<T: Copy, U: Copy, V: Copy>(
    __args: Ptr<MakeFromTupleClosure<UniformDistributionWrapper<T, U>, Ptr<V>>>,
    __args_2: T,
    __args_3: T,
) -> UniformDistributionWrapper<T, U>
where
    U: uniform_helper::New<T>,
    IntervalClosedOpenTag: UniformUpperBound<T>,
{
    __args.call_ref(__args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_make_from_tuple_closure_f64<T: Copy>(
    __args: Ptr<MakeFromTupleClosure<T, Ptr<TupleF64>>>,
    __args_2: f64,
) -> T
where
    T: NewWithMean,
{
    __args.call_f64(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_destroy_closure<T: Copy, const N: usize, U: Copy>(
    __args: Ptr<DestroyClosure<T>>,
    __args_2: Ptr<__alt<N, U>>,
) where
    __alt<N, U>: Destroy_2,
{
    __args.call(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_generic_construct_closure<_Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __args: Ptr<GenericConstructClosure<T, U, V>>,
    __args_2: W,
) where
    GenericConstructClosure<T, U, V>: CallWithRhsAlt<W, _Args1, X>,
{
    <GenericConstructClosure<T, U, V> as CallWithRhsAlt<W, _Args1, X>>::call(&__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_generic_construct_closure_4<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __args: Ptr<GenericConstructClosure<T, U, V>>,
    __args_2: Ptr<__alt<0, W>>,
) where
    Ptr<V>: ConstructAtCopyAssignable<in_place_index_t<0>, Ptr<W>, X, ()>,
{
    __args.call_8::<W, X>(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_generic_construct_closure_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __args: Ptr<GenericConstructClosure<T, U, V>>,
    __args_2: Ptr<__alt<1, W>>,
) where
    V: NewWithInPlaceIndexTAndArgs<1, Ptr<W>, X>,
{
    __args.call_5::<W, X>(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_generic_construct_closure_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    __args: Ptr<GenericConstructClosure<T, U, UnionAvailable<V, 0, W>>>,
    __args_2: Ptr<__alt<2, X>>,
) where
    UnionAvailable<V, 0, W>: ConstructInPlaceIndexT<2, X, Y>,
{
    __args.call_6::<X, Y>(__args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_generic_assign_closure<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    const N: usize,
    Y: Copy,
    Z: Copy,
>(
    __args: Ptr<GenericAssignClosure<__traits_3<T, U, V>, W, X>>,
    __args_2: Ptr<__alt<N, Y>>,
    __args_3: Ptr<__alt<N, Y>>,
) where
    __assignment<__traits_3<T, U, V>, __copy_constructor<__traits_3<T, U, V>, X>>: AssignAlt<N, Y, Y, Z>,
{
    __args.call::<N, Y, Z>(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_ptr_2<T: Copy>(__args: impl Fn(Ptr<T>) + Copy, __args_2: Ptr<T>) { __args(__args_2); }

#[inline]
pub unsafe fn __invoke_hash_key<T: Copy, U: Copy, const N: bool, const M: usize, V: Copy>(
    __args: Ptr<HashKey<T, U, N, M, V>>,
    __args_2: usize,
) -> usize
where
    HashKey<T, U, N, M, V>: CallWithSeed,
{
    <HashKey<T, U, N, M, V> as CallWithSeed>::call(&__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2<T: Copy, U: Copy, V: Copy>(
    __args: Option<unsafe fn(T, U) -> V>,
    __args_2: T,
    __args_3: U,
) -> V {
    rt::known(__args)(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref_2<T: Copy>(__args: Option<unsafe fn(*const T) -> bool>, __args_2: Ptr<T>) -> bool {
    rt::known(__args)(__args_2.raw())
}

#[inline]
pub unsafe fn __invoke_fn_ref_4<T: Copy>(
    __args: Option<unsafe fn(*const T, *const T) -> bool>,
    __args_2: Ptr<T>,
    __args_3: Ptr<T>,
) -> bool {
    rt::known(__args)(__args_2.raw(), __args_3.raw())
}

#[inline]
pub unsafe fn __invoke_member_ref<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __args: Ptr<rt::MemberFn>,
    __args_2: Ptr<T>,
    __args_3: U,
    __args_4: V,
) -> W {
    (*__args).get::<unsafe fn(*mut T, X, X) -> W, _>(__args_2)(
        (*__args).adjust(__args_2).raw(),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_new_js_dispatch_handle_closure<T: Copy>(__args: Ptr<NewJSDispatchHandleClosure<T>>) -> bool {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_virtual_arguments_object_closure_branch_builder<const N: u8>(
    __args: Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<N>>,
    __args_2: Ptr<BranchBuilder<MaglevGraphBuilder>>,
) -> BranchResult {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_virtual_arguments_object_closure_build_virtual_arguments_object_closure<const N: u8>(
    __args: Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<N>>,
) -> Ptr<SmiConstant> {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_virtual_arguments_object_closure_build_virtual_arguments_object_closure_2<const N: u8>(
    __args: Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<N>>,
) -> Ptr<ValueNode> {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_visit_compare_operation_closure_branch_builder<const N: u8>(
    __args: Ptr<MaglevGraphBuilderVisitCompareOperationClosure<N>>,
    __args_2: Ptr<BranchBuilder<MaglevGraphBuilder>>,
) -> BranchResult {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_visit_compare_operation_closure_visit_compare_operation_closure<const N: u8>(
    __args: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_3<N>>,
) -> Ptr<RootConstant> {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_visit_compare_operation_closure_visit_compare_operation_closure_2<const N: u8>(
    __args: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_4<N>>,
) -> ReduceResult
where
    FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>: function_ref::New<
            MaglevGraphBuilderVisitCompareOperationClosure_2<N>,
            Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<N>>,
        >,
    FunctionRef<unsafe fn(usize) -> ReduceResult>: function_ref::New<
            MaglevGraphBuilderVisitCompareOperationClosure_5<N>,
            Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<N>>,
        > + function_ref::New<
            MaglevGraphBuilderVisitCompareOperationClosure_6<N>,
            Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<N>>,
        >,
{
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_visit_compare_operation_closure_branch_builder_2<const N: u8>(
    __args: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<N>>,
    __args_2: Ptr<BranchBuilder<MaglevGraphBuilder>>,
) -> BranchResult {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_visit_compare_operation_closure_visit_compare_operation_closure_3<const N: u8>(
    __args: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<N>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_visit_compare_operation_closure_visit_compare_operation_closure_4<const N: u8>(
    __args: Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<N>>,
) -> Ptr<RootConstant> {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_build_named_access_closure(__args: Ptr<TryBuildNamedAccessClosure>) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_build_proxy_property_access_closure_branch_builder(
    __args: Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure>,
    __args_2: Ptr<BranchBuilder<MaglevGraphBuilder>>,
) -> BranchResult {
    __args.call(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_build_proxy_property_access_closure_try_build_proxy_property_access_closure(
    __args: Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_build_proxy_property_access_closure_try_build_proxy_property_access_closure_2(
    __args: Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_with_array_iteration_args_closure<T: Copy, U: Copy>(
    __args: Ptr<TryWithArrayIterationArgsClosure<T, U>>,
) -> ReduceResult
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        maglev_map_inference::KnownNodeAspects
            + EmitAbruptBlockEnd<DeoptimizeReason, Deopt, Ptr<DeoptimizeReason>>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToInt32>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiUntag>
            + AttachExtraInfoAndAddToGraph<CheckedSmiUntag>
            + AttachExtraInfoAndAddToGraph<Trap>
            + AttachExtraInfoAndAddToGraph<CheckMaglevType>
            + AttachExtraInfoAndAddToGraph<TruncateUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedIntPtrToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeInt32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeUint32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeIntPtrToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<Int32Add>
            + Select<T, U, MaglevReducerBuildInt32MaxClosure_3<T, U>>,
    FunctionRef<unsafe fn(usize) -> ReduceResult>: function_ref::New<MaglevReducerBuildInt32MaxClosure_2<T>, Ptr<MaglevReducerBuildInt32MaxClosure_2<T>>>
        + function_ref::New<MaglevReducerBuildInt32MaxClosure<T>, Ptr<MaglevReducerBuildInt32MaxClosure<T>>>,
{
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_with_array_iteration_args_closure_2<T: Copy>(
    __args: Ptr<TryWithArrayIterationArgsClosure_2<T>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_reduce_array_prototype_at_closure<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_4<T, U>>,
) -> ReduceResult
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        maglev_map_inference::KnownNodeAspects
            + EmitAbruptBlockEnd<DeoptimizeReason, Deopt, Ptr<DeoptimizeReason>>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToInt32>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiUntag>
            + AttachExtraInfoAndAddToGraph<CheckedSmiUntag>
            + AttachExtraInfoAndAddToGraph<Trap>
            + AttachExtraInfoAndAddToGraph<CheckMaglevType>
            + AttachExtraInfoAndAddToGraph<TruncateUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedIntPtrToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeInt32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeUint32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeIntPtrToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<Int32Add>,
{
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_reduce_array_prototype_at_closure_2<T: Copy>(
    __args: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_3<T>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_reduce_array_prototype_at_closure_3<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_5<T, U>>,
) -> ReduceResult
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        SelectTryReduceArrayPrototypeAtClosure<T, U, MaglevReducerTryReduceArrayPrototypeAtClosure_7<T, U>>,
    FunctionRef<unsafe fn(usize) -> ReduceResult>: function_ref::New<
            MaglevReducerTryReduceArrayPrototypeAtClosure<T, U>,
            Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure<T, U>>,
        > + function_ref::New<
            MaglevReducerTryReduceArrayPrototypeAtClosure_2<T, U>,
            Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_2<T, U>>,
        >,
{
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_reduce_array_prototype_at_closure_4<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure<T, U>>,
) -> ReduceResult
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        maglev_map_inference::KnownNodeAspects
            + EmitAbruptBlockEnd<AbortReason, Abort, Ptr<AbortReason>>
            + EmitAbruptBlockEnd<DeoptimizeReason, Deopt, Ptr<DeoptimizeReason>>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToInt32>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiUntag>
            + AttachExtraInfoAndAddToGraph<CheckedSmiUntag>
            + AttachExtraInfoAndAddToGraph<Trap>
            + AttachExtraInfoAndAddToGraph<CheckMaglevType>
            + AttachExtraInfoAndAddToGraph<TruncateUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedIntPtrToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeInt32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeUint32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeIntPtrToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<LoadHoleyFixedDoubleArrayElement>
            + AttachExtraInfoAndAddToGraph<LoadFixedDoubleArrayElement>
            + AttachExtraInfoAndAddToGraph<LoadTaggedField>
            + AttachExtraInfoAndAddToGraph<LoadFixedArrayElement>
            + AttachExtraInfoAndAddToGraph<ConvertHoleToUndefined>,
{
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_reduce_array_prototype_at_closure_5<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_2<T, U>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_reduce_array_prototype_at_closure_6<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_6<T, U>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_int32_max_closure<T: Copy>(
    __args: Ptr<MaglevReducerBuildInt32MaxClosure<T>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_int32_max_closure_2<T: Copy>(
    __args: Ptr<MaglevReducerBuildInt32MaxClosure_2<T>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_int32_min_closure<T: Copy>(
    __args: Ptr<MaglevReducerBuildInt32MinClosure<T>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_int32_min_closure_2<T: Copy>(
    __args: Ptr<MaglevReducerBuildInt32MinClosure_2<T>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_int32_sign_closure<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerBuildInt32SignClosure_3<T, U>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_int32_sign_closure_2<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerBuildInt32SignClosure_4<T, U>>,
) -> ReduceResult
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        SelectBuildInt32SignClosure<T, U, MaglevReducerBuildInt32SignClosure_5<T, U>>,
    FunctionRef<unsafe fn(usize) -> ReduceResult>: function_ref::New<MaglevReducerBuildInt32SignClosure<T, U>, Ptr<MaglevReducerBuildInt32SignClosure<T, U>>>
        + function_ref::New<MaglevReducerBuildInt32SignClosure_2<T, U>, Ptr<MaglevReducerBuildInt32SignClosure_2<T, U>>>,
{
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_int32_sign_closure_3<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerBuildInt32SignClosure<T, U>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_int32_sign_closure_4<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerBuildInt32SignClosure_2<T, U>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_float64_sign_closure<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerBuildFloat64SignClosure_3<T, U>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_float64_sign_closure_2<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerBuildFloat64SignClosure_4<T, U>>,
) -> ReduceResult
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        SelectBuildFloat64SignClosure<T, U, MaglevReducerBuildFloat64SignClosure_5<T, U>>,
    FunctionRef<unsafe fn(usize) -> ReduceResult>: function_ref::New<MaglevReducerBuildFloat64SignClosure<T, U>, Ptr<MaglevReducerBuildFloat64SignClosure<T, U>>>
        + function_ref::New<MaglevReducerBuildFloat64SignClosure_2<T>, Ptr<MaglevReducerBuildFloat64SignClosure_2<T>>>,
{
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_float64_sign_closure_3<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerBuildFloat64SignClosure<T, U>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_build_float64_sign_closure_4<T: Copy>(
    __args: Ptr<MaglevReducerBuildFloat64SignClosure_2<T>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_reduce_string_prototype_char_at_closure<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerTryReduceStringPrototypeCharAtClosure<T, U>>,
) -> ReduceResult
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        maglev_map_inference::KnownNodeAspects
            + EmitAbruptBlockEnd<DeoptimizeReason, Deopt, Ptr<DeoptimizeReason>>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToInt32>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiUntag>
            + AttachExtraInfoAndAddToGraph<CheckedSmiUntag>
            + AttachExtraInfoAndAddToGraph<Trap>
            + AttachExtraInfoAndAddToGraph<CheckMaglevType>
            + AttachExtraInfoAndAddToGraph<TruncateUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedIntPtrToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeInt32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeUint32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeIntPtrToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<StringAt>,
{
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_reduce_string_prototype_char_at_closure_2<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerTryReduceStringPrototypeCharAtClosure_2<T, U>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_reduce_string_prototype_char_code_at_closure<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<T, U>>,
) -> ReduceResult
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        maglev_map_inference::KnownNodeAspects
            + EmitAbruptBlockEnd<DeoptimizeReason, Deopt, Ptr<DeoptimizeReason>>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToInt32>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiUntag>
            + AttachExtraInfoAndAddToGraph<CheckedSmiUntag>
            + AttachExtraInfoAndAddToGraph<Trap>
            + AttachExtraInfoAndAddToGraph<CheckMaglevType>
            + AttachExtraInfoAndAddToGraph<TruncateUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedIntPtrToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeInt32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeUint32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeIntPtrToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<BuiltinStringPrototypeCharCodeOrCodePointAt>,
{
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_reduce_string_prototype_char_code_at_closure_2<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<T, U>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_reduce_string_prototype_code_point_at_closure<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerTryReduceStringPrototypeCodePointAtClosure<T, U>>,
) -> ReduceResult
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        maglev_map_inference::KnownNodeAspects
            + EmitAbruptBlockEnd<DeoptimizeReason, Deopt, Ptr<DeoptimizeReason>>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToInt32>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiUntag>
            + AttachExtraInfoAndAddToGraph<CheckedSmiUntag>
            + AttachExtraInfoAndAddToGraph<Trap>
            + AttachExtraInfoAndAddToGraph<CheckMaglevType>
            + AttachExtraInfoAndAddToGraph<TruncateUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedIntPtrToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeInt32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeUint32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeIntPtrToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<BuiltinStringPrototypeCharCodeOrCodePointAt>,
{
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_reduce_string_prototype_code_point_at_closure_2<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<T, U>>,
) -> ReduceResult {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_reduce_string_prototype_slice_closure<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerTryReduceStringPrototypeSliceClosure<T, U>>,
) -> Ptr<RootConstant> {
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_reduce_string_prototype_slice_closure_2<T: Copy, U: Copy>(
    __args: Ptr<MaglevReducerTryReduceStringPrototypeSliceClosure_2<T, U>>,
) -> ReduceResult
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        maglev_map_inference::KnownNodeAspects
            + EmitAbruptBlockEnd<DeoptimizeReason, Deopt, Ptr<DeoptimizeReason>>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToInt32>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiUntag>
            + AttachExtraInfoAndAddToGraph<CheckedSmiUntag>
            + AttachExtraInfoAndAddToGraph<Trap>
            + AttachExtraInfoAndAddToGraph<CheckMaglevType>
            + AttachExtraInfoAndAddToGraph<TruncateUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedIntPtrToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeInt32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeUint32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeIntPtrToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<Int32Subtract>
            + AttachExtraInfoAndAddToGraph<StringAt>,
{
    __args.call()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_get_buffer_size_and_alignment_for_closure<T: Copy>(
    __args: Ptr<GetBufferSizeAndAlignmentForClosure<T>>,
    __args_2: usize,
    __args_3: i32,
) where
    GetBufferSizeAndAlignmentForClosure<T>: CallWithIndex,
{
    <GetBufferSizeAndAlignmentForClosure<T> as CallWithIndex>::call(&__args, __args_2, __args_3);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_get_fuzz_test_fuzzer_factory_closure<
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
    T2_9: Copy,
>(
    __args: Ptr<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>,
    __args_2: Ptr<FuzzTest>,
) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>
where
    GetFuzzTestFuzzerFactoryClosure<T, U, V, W>:
        CallWithTest<X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9>,
{
    <GetFuzzTestFuzzerFactoryClosure<T, U, V, W> as CallWithTest<
        X,
        Y,
        Z,
        T2,
        T2_2,
        T2_3,
        T2_4,
        T2_5,
        T2_6,
        T2_7,
        T2_8,
        T2_9,
    >>::call(&__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_binary_output_visitor<T: Copy>(__args: Ptr<BinaryOutputVisitor>, __args_2: T)
where
    BinaryOutputVisitor: CallWithValue<T>,
{
    <BinaryOutputVisitor as CallWithValue<T>>::call(&__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_impl_beta<T: Copy>(__args: Ptr<ImplBeta<T>>, __args_2: T, __args_3: T) -> T
where
    ImplBeta<T>: CallWithF64<T>,
{
    <ImplBeta<T> as CallWithF64<T>>::call(&__args, __args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_impl_exponential<T: Copy>(__args: Ptr<ImplExponential<T>>, __args_2: T) -> T
where
    ImplExponential<T>: CallWithLambda_2<T>,
{
    <ImplExponential<T> as CallWithLambda_2<T>>::call(&__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_impl_gaussian<T: Copy>(__args: Ptr<ImplGaussian<T>>, __args_2: T, __args_3: T) -> T
where
    ImplGaussian<T>: CallWithMean<T>,
{
    <ImplGaussian<T> as CallWithMean<T>>::call(&__args, __args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_impl_log_uniform<T: Copy>(
    __args: Ptr<ImplLogUniform<T>>,
    __args_2: T,
    __args_3: T,
    __args_4: T,
) -> T
where
    ImplLogUniform<T>: CallWithI8<T>,
{
    <ImplLogUniform<T> as CallWithI8<T>>::call(&__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_impl_poisson<T: Copy>(__args: Ptr<ImplPoisson<T>>, __args_2: f64) -> T
where
    ImplPoisson<T>: CallWithLambda<T>,
{
    <ImplPoisson<T> as CallWithLambda<T>>::call(&__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_impl_uniform_ref<T: Copy, U: Copy>(
    __args: Ptr<ImplUniform<T>>,
    __args_2: U,
    __args_3: T,
    __args_4: T,
) -> T
where
    ImplUniform<T>: register_absl_fuzzing_mocks::Call<U, T>,
{
    <ImplUniform<T> as register_absl_fuzzing_mocks::Call<U, T>>::call(&__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_impl_uniform_impl_uniform<T: Copy>(__args: Ptr<ImplUniform<T>>, __args_2: T, __args_3: T) -> T
where
    ImplUniform<T>: register_absl_fuzzing_mocks::Call<IntervalClosedOpenTag, T>,
{
    __args.call_with_min(__args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_impl_uniform<T: Copy>(__args: Ptr<ImplUniform<T>>) -> T
where
    ImplUniform<T>: Call<T>,
{
    <ImplUniform<T> as Call<T>>::call(&__args)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_impl_zipf<T: Copy>(__args: Ptr<ImplZipf<T>>, __args_2: T, __args_3: f64, __args_4: f64) -> T
where
    ImplZipf<T>: CallWithI8AndValue<T>,
{
    <ImplZipf<T> as CallWithI8AndValue<T>>::call(&__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_output_visitor<T: Copy>(__args: Ptr<OutputVisitor>, __args_2: T)
where
    OutputVisitor: CallWithValueIrObject<T>,
{
    <OutputVisitor as CallWithValueIrObject<T>>::call(&__args, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_member_ref_member(__args: Ptr<rt::MemberFn>, __args_2: Ptr<LoopInfo>) -> i32 {
    (*__args).get::<unsafe fn(*mut LoopInfo) -> i32, _>(__args_2)((*__args).adjust(__args_2).raw())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_member_bind_front_t<T: Copy, U: Copy>(
    __args: Ptr<__bind_front_t<Ptr<CanonicalEquality>>>,
    __args_2: T,
    __args_3: T,
) -> bool
where
    Ptr<rt::MemberFn>:
        InvokeAnalyzeClosure<Ptr<CanonicalEquality>, T, T, bool, Ptr<Ptr<CanonicalEquality>>, Ptr<U>, Ptr<U>>,
{
    __args.call_with_2_args::<T, U>(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_convert_to_bool<T: Copy, U: Copy, V: Copy>(
    __args: __convert_to_bool<T>,
    __args_2: U,
    __args_3: U,
) -> bool
where
    __convert_to_bool<T>: CallWithT1<U, Ptr<V>>,
{
    <__convert_to_bool<T> as CallWithT1<U, Ptr<V>>>::call(&__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_equal_to<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: __equal_to,
    __args_2: T,
    __args_3: U,
) -> bool
where
    __equal_to: algorithm::CallWithValue<T, U, V, W>,
{
    <__equal_to as algorithm::CallWithValue<T, U, V, W>>::call(&__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_identity<T: Copy>(__args: __identity, __args_2: Ptr<T>) -> Ptr<T> { __args.call(__args_2) }

#[inline]
pub unsafe fn __invoke_void<T: Copy>(__args: LessVoid, __args_2: T, __args_3: T) -> bool
where
    LessVoid: CallWithLhs<T, T>,
{
    <LessVoid as CallWithLhs<T, T>>::call(&__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_convert_to_bool_value_visitor<T: Copy, U: Copy, const N: usize, V: Copy>(
    __args: Ptr<__value_visitor<__convert_to_bool<T>>>,
    __args_2: U,
    __args_3: U,
) -> bool
where
    __value_visitor<__convert_to_bool<T>>: CallWith2Alts<U, Ptr<__alt<N, V>>>,
{
    <__value_visitor<__convert_to_bool<T>> as CallWith2Alts<U, Ptr<__alt<N, V>>>>::call(&__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_usize<T: Copy, const N: usize, const M: usize, U: Copy, const K: usize>(
    __args: Option<unsafe fn(usize, T, usize, usize, usize) -> array<i8, N>>,
    __args_2: FormattedStringPartI8<[i8; M]>,
    __args_3: FormattedStringPart<U>,
    __args_4: FormattedStringPartI8<[i8; K]>,
    __args_5: FormattedStringPart<usize>,
    __args_6: FormattedStringPartI8<[i8; 2]>,
) -> array<i8, N> {
    rt::known(__args)(
        rt::same_bytes(__args_2),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
    )
}

#[inline]
pub unsafe fn __invoke_fn<T: Copy, const N: usize, U: Copy>(
    __args: Option<unsafe fn(T) -> array<i8, N>>,
    __args_2: U,
) -> array<i8, N> {
    rt::known(__args)(rt::same_bytes(__args_2))
}

#[inline]
pub unsafe fn __invoke_4<T: Copy>(__args: Option<unsafe fn() -> T>) -> T { rt::known(__args)() }

#[inline]
pub unsafe fn __invoke_3<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __args: Option<unsafe fn(T, U) -> V>,
    __args_2: W,
    __args_3: X,
) -> V {
    rt::known(__args)(rt::same_bytes(__args_2), rt::same_bytes(__args_3))
}

#[inline]
pub unsafe fn __invoke_fn_fn<T: Copy, const N: usize, U: Copy, V: Copy, W: Copy>(
    __args: Option<unsafe fn(T, usize, usize) -> array<i8, N>>,
    __args_2: U,
    __args_3: V,
    __args_4: W,
) -> array<i8, N> {
    rt::known(__args)(rt::same_bytes(__args_2), rt::same_bytes(__args_3), rt::same_bytes(__args_4))
}

#[inline]
pub unsafe fn __invoke_fn_formatted_string_part<T: Copy, const N: usize, const M: usize, const K: usize>(
    __args: Option<unsafe fn(usize, usize, usize, T) -> array<i8, N>>,
    __args_2: FormattedStringPartI8<[i8; M]>,
    __args_3: FormattedStringPart<usize>,
    __args_4: FormattedStringPartI8<[i8; K]>,
    __args_5: FormattedStringPart<T>,
) -> array<i8, N> {
    rt::known(__args)(
        rt::same_bytes(__args_2),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
    )
}

#[inline]
pub unsafe fn __invoke_fn_function<T: Copy>(ret: Ptr<T>, __args: Ptr<function<*mut T>>) { __args.call(ret); }

#[inline]
pub unsafe fn __invoke_identity_2<T: Copy>(__args: identity, __args_2: Ptr<T>) -> Ptr<T> { __args.call(__args_2) }

#[inline]
pub unsafe fn __invoke_plus<_Args1: Copy>(__args: plus<_Args1>, __args_2: _Args1, __args_3: _Args1) -> _Args1
where
    plus<_Args1>: CallWithU32<_Args1>,
{
    <plus<_Args1> as CallWithU32<_Args1>>::call(&__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_less<_Args1: Copy, _Args2: Copy, T: Copy>(__args: RangesLess, __args_2: T, __args_3: T) -> bool
where
    RangesLess: CallWithI32AndValue<T, _Args1, _Args2>,
{
    <RangesLess as CallWithI32AndValue<T, _Args1, _Args2>>::call(&__args, __args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_impl<_Args2: Copy, T: Copy, U: Copy>(
    __args: Ptr<ActionIgnoreArgs<ReturnActionImpl<T, U>>>,
    __args_2: Ptr<Ptr<Isolate>>,
    __args_3: Ptr<_Args2>,
) -> U {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_std_function_adaptor_ptr<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: StdFunctionAdaptor<T>,
    __args_2: Ptr<U>,
) -> V
where
    StdFunctionAdaptor<T>: CallWithArgs<U, V, Ptr<W>>,
{
    <StdFunctionAdaptor<T> as CallWithArgs<U, V, Ptr<W>>>::call(&__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_std_function_adaptor_isolate<_Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: StdFunctionAdaptor<T>,
    __args_2: Ptr<U>,
    __args_3: V,
) -> W
where
    StdFunctionAdaptor<T>: CallWith2Args<U, V, W, _Args2>,
{
    <StdFunctionAdaptor<T> as CallWith2Args<U, V, W, _Args2>>::call(&__args, __args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_action_adaptor_ptr<T: Copy, U: Copy>(
    __args: ActionAdaptor<function_2<*mut T, U>>,
    __args_2: Ptr<T>,
) -> U {
    __args.call(__args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_action_adaptor_isolate<_Args2: Copy, T: Copy, U: Copy>(
    __args: ActionAdaptor<function_4<*mut Isolate, T, U>>,
    __args_2: Ptr<Isolate>,
    __args_3: _Args2,
) -> U
where
    OnceAction<function_4<*mut Isolate, T, U>>: gmock_spec_builders::Call<_Args2, U>,
{
    __args.call::<_Args2>(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn_ref_formatted_value<T: Copy>(
    __args: Option<unsafe fn(*mut isolate::Isolate, *const FormattedValue) -> MaybeDirectHandle<T>>,
    __args_2: Ptr<isolate::Isolate>,
    __args_3: Ptr<FormattedValue>,
) -> MaybeDirectHandle<T> {
    rt::known(__args)(__args_2.raw(), __args_3.raw())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_live_range_ordering(
    __args: LiveRangeOrdering,
    __args_2: Ptr<LiveRange>,
    __args_3: Ptr<LiveRange>,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_first_less_than<T: Copy>(
    __args: Ptr<FirstLessThan<T>>,
    __args_2: Ptr<pair<span<u8>, T>>,
    __args_3: Ptr<pair<span<u8>, T>>,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref<T: Copy>(__args: Option<unsafe fn(*mut T)>, __args_2: Ptr<T>) {
    rt::known(__args)(__args_2.raw());
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn_ref_3<_Args2: Copy, _Args5: Copy, T: Copy, U: Copy, V: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, T, u8, u8, U, *mut V)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: _Args2,
    __args_4: Register,
    __args_5: Register,
    __args_6: _Args5,
    __args_7: Ptr<V>,
) {
    rt::known(__args)(
        __args_2.raw(),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        __args_7.raw(),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn_ref_ptr<_Args2: Copy, _Args4: Copy, T: Copy, U: Copy, V: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, T, u8, U, *mut V)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: _Args2,
    __args_4: Register,
    __args_5: _Args4,
    __args_6: Ptr<V>,
) {
    rt::known(__args)(
        __args_2.raw(),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        __args_6.raw(),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn_ref_zone_label_ref<_Args2: Copy, _Args3: Copy, _Args4: Copy, T: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, T, usize)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
    __args_6: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2.raw(),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn_ref_fn<_Args2: Copy, _Args3: Copy, _Args4: Copy, T: Copy, U: Copy, V: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, T, U, V)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) {
    rt::known(__args)(__args_2.raw(), rt::same_bytes(__args_3), rt::same_bytes(__args_4), rt::same_bytes(__args_5));
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn_ref_move<T: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, *mut T)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: Ptr<T>,
) {
    rt::known(__args)(__args_2.raw(), __args_3.raw());
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn_ref_fn_zone_label_ref<T: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut T)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: Ptr<T>,
) {
    rt::known(__args)(__args_2.raw(), rt::same_bytes(__args_3), rt::same_bytes(__args_4), __args_5.raw());
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn_ref_register<_Args6: Copy, T: Copy, U: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut T, u8, u8, U)>,
    __args_2: Ptr<MaglevAssembler>,
    __args_3: ZoneLabelRef,
    __args_4: Ptr<T>,
    __args_5: Register,
    __args_6: Register,
    __args_7: _Args6,
) {
    rt::known(__args)(
        __args_2.raw(),
        rt::same_bytes(__args_3),
        __args_4.raw(),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_ptr<T: Copy>(__args: Ptr<rt::MemberFn>, __args_2: Ptr<T>) {
    (*__args).get::<unsafe fn(*mut T), _>(__args_2)((*__args).adjust(__args_2).raw());
}

pub trait CallWith3ArgsAndArgs<T, U, _Tp, _Args0, _Args1>: Sized {
    unsafe fn call(&self, __args: T, __args_2: U, __args_3: U) -> _Tp;
}

pub trait CallWith2Alts<T, _Alts0>: Sized {
    unsafe fn call(&self, __alts: T, __alts_2: T) -> bool;
}

pub trait CallWithRhsAlt<T, __rhs_alt_auto, U>: Sized {
    unsafe fn call(&self, __rhs_alt: T);
}

pub trait CallWithT1<T, _T1>: Sized {
    unsafe fn call(&self, __t1: T, __t2: T) -> bool;
}

#[cfg(feature = "redline")]
rt::forward!(Ptr<RunClosure_2> as InvokeTestBodyClosure<Ptr<string>, bool, Ptr<RunClosure_2>, Ptr<string>, 0>: __invoke(__args: Self, __args_2: Ptr<string>) -> bool = __invoke_run_closure_ref);
#[cfg(feature = "redline")]
rt::forward!(Ptr<RunClosure_4> as InvokeTestBodyClosure<Ptr<string>, bool, Ptr<RunClosure_4>, Ptr<string>, 0>: __invoke(__args: Self, __args_2: Ptr<string>) -> bool = __invoke_run_closure_ref_2);
#[cfg(feature = "redline")]
rt::forward!(Ptr<RunClosure> as InvokeTestBodyClosure<Ptr<string>, bool, Ptr<RunClosure>, Ptr<string>, 0>: __invoke(__args: Self, __args_2: Ptr<string>) -> bool = __invoke_run_closure_ref_3);
#[cfg(feature = "redline")]
rt::forward!(Ptr<RunClosure_3> as InvokeTestBodyClosure<Ptr<string>, bool, Ptr<RunClosure_3>, Ptr<string>, 0>: __invoke(__args: Self, __args_2: Ptr<string>) -> bool = __invoke_run_closure_ref_4);
#[cfg(feature = "redline")]
rt::forward!(Ptr<HarnessRunClosure> as thread::Invoke: __invoke(__args: Self) = type_traits::__invoke_run_closure);
#[cfg(feature = "redline")]
rt::forward!(Ptr<vector<string, allocator<string>>> as InvokeRunSelftestClosure<RunSelftestClosure, Ptr<RunSelftestClosure>>: __invoke(ret: Self, __args: Ptr<RunSelftestClosure>) = __invoke_run_selftest_closure);
#[cfg(feature = "redline")]
rt::forward!(UngeneratedKind as algorithm::Invoke<UngeneratedKind, Ptr<UngeneratedKind>>: __invoke(__args: impl Fn(UngeneratedKind) -> bool + Copy, __args_2: Self) -> bool = __invoke_ungenerated_kind);
#[cfg(feature = "redline")]
rt::forward!(Ptr<ShellReduceClosure> as InvokeTestBodyClosure<Ptr<string>, bool, Ptr<ShellReduceClosure>, Ptr<string>, 0>: __invoke(__args: Self, __args_2: Ptr<string>) -> bool = __invoke_reduce_closure);
#[cfg(feature = "redline")]
rt::forward!(Ptr<ShellReduceClosure_2> as InvokeTestBodyClosure<Ptr<string>, bool, Ptr<ShellReduceClosure_2>, Ptr<string>, 0>: __invoke(__args: Self, __args_2: Ptr<string>) -> bool = __invoke_reduce_closure_2);
#[cfg(feature = "redline")]
rt::forward!(Ptr<ShellReduceClosure_4> as InvokeTestBodyClosure<Ptr<string>, bool, Ptr<ShellReduceClosure_4>, Ptr<string>, 0>: __invoke(__args: Self, __args_2: Ptr<string>) -> bool = __invoke_reduce_closure_3);
#[cfg(feature = "redline")]
rt::forward!(Ptr<ShellReduceClosure_3> as InvokeTestBodyClosure<Ptr<string>, bool, Ptr<ShellReduceClosure_3>, Ptr<string>, 0>: __invoke(__args: Self, __args_2: Ptr<string>) -> bool = __invoke_reduce_closure_4);
#[cfg(feature = "redline")]
rt::forward!(Ptr<ScopesClosure> as mutex::Invoke: __invoke(__args: Self) = __invoke_scopes_closure);

#[cfg(feature = "redline")]
impl<T: Copy> InvokeTestBodyClosure<Ptr<T>, bool, Ptr<PickRelatedClosure<T>>, Ptr<T>, 0>
    for Ptr<PickRelatedClosure<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) -> bool { __invoke_pick_related_closure::<T>(__args, __args_2) }
}

#[cfg(feature = "redline")]
impl InvokeOnAddedClosure<u32, u32, Ptr<u32>, Ptr<u32>> for Ptr<OnAddedClosure> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u32, __args_3: u32) -> bool {
        __invoke_on_added_closure(__args, __args_2, __args_3)
    }
}

impl algorithm::Invoke<usize, Ptr<usize>> for usize {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(usize) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_closure_7(__args, __args_2)
    }
}

#[cfg(feature = "redline")]
rt::forward!(Ptr<vector<string, allocator<string>>> as InvokeRunSelftestClosure<StartClosure, Ptr<StartClosure>>: __invoke(ret: Self, __args: Ptr<StartClosure>) = __invoke_start_closure);
#[cfg(feature = "redline")]
rt::forward!(Ptr<LaunchClosure> as thread::Invoke: __invoke(__args: Self) = __invoke_launch_closure);
#[cfg(feature = "redline")]
rt::forward!(Ptr<ProcessCrashClosure> as InvokeHashNodeClosure<bool, Ptr<ProcessCrashClosure>, 0, (), ()>: __invoke(__args: Self) -> bool = __invoke_process_crash_closure);

impl algorithm::Invoke<u32, Ptr<u32>> for u32 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(u32) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_closure_3(__args, __args_2)
    }
}

impl<U: Copy, T: Copy, V: Copy, T_2: Copy> InvokeTargetFlagEntry<U, Ptr<T>, Ptr<V>> for Ptr<T_2> {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(Ptr<T_2>, U) -> bool + Copy, __args_2: Self, __args_3: U) -> bool {
        __invoke_closure::<T_2, U>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "redline")]
rt::forward!(Ptr<FuzzOneClosure> as Invoke<Ptr<FuzzOneClosure>>: __invoke(__args: Self) = __invoke_fuzz_one_closure);
#[cfg(feature = "redline")]
rt::forward!(Ptr<InitializeProcessOnceClosure> as mutex::Invoke: __invoke(__args: Self) = __invoke_initialize_process_once_closure);

impl algorithm::Invoke<i8, Ptr<i8>> for i8 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(i8) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_closure_5(__args, __args_2)
    }
}

#[cfg(feature = "redline")]
impl
    InvokeU8<
        pair<BuilderSlot, Ptr<Statement>>,
        pair<BuilderSlot, Ptr<Statement>>,
        Ptr<pair<BuilderSlot, Ptr<Statement>>>,
        Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    > for Ptr<ExploreMutatorMutateClosure>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
        __args_3: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    ) -> bool {
        __invoke_mutate_closure(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "redline")]
rt::forward!(Ptr<PickGeneratorClosure> as InvokeTestBodyClosure<Ptr<Generator>, bool, Ptr<PickGeneratorClosure>, Ptr<Generator>, 0>: __invoke(__args: Self, __args_2: Ptr<Generator>) -> bool = __invoke_pick_generator_closure);

#[cfg(feature = "redline")]
impl
    InvokeU8<
        pair<BuilderSlot, Ptr<Statement>>,
        pair<BuilderSlot, Ptr<Statement>>,
        Ptr<pair<BuilderSlot, Ptr<Statement>>>,
        Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    > for Ptr<ProbingMutatorMutateClosure>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
        __args_3: Ptr<pair<BuilderSlot, Ptr<Statement>>>,
    ) -> bool {
        __invoke_mutate_closure_2(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<AllOfClosure> as InvokeAllOfClosure<bool, Ptr<bool>>: __invoke(__args: Self, __args_2: bool) -> bool = __invoke_all_of_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<AllEqualClosureOpIndex> as InvokeAllOfClosure<OpIndex, Ptr<OpIndex>>: __invoke(__args: Self, __args_2: OpIndex) -> bool = __invoke_all_equal_closure_op_index);
#[cfg(feature = "v8")]
rt::forward!(Ptr<AllEqualClosureNodeUses> as InvokeAllOfClosure<Ptr<node::Node>, Ptr<node::Node>>: __invoke(__args: Self, __args_2: Ptr<node::Node>) -> bool = __invoke_all_equal_closure_node);

impl<T: Copy, U: Copy> InvokeIncClosure<T, Ptr<U>, Ptr<T>, Ptr<Ptr<U>>> for Ptr<IncClosure<T, Ptr<U>>>
where
    IncClosure<T, Ptr<U>>: CallWith2Iterators<T, U>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>, __args_3: Ptr<Ptr<U>>) {
        __invoke_inc_closure::<T, U>(__args, __args_2, __args_3)
    }
}

impl<T: Copy> Invoke<Ptr<CallOnceClosure<T>>> for Ptr<CallOnceClosure<T>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) { __invoke_call_once_closure::<T>(__args) }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
rt::forward!(Ptr<CallOnceClosureCodeRange> as Invoke<Ptr<CallOnceClosureCodeRange>>: __invoke(__args: Self) = __invoke_call_once_closure_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<once::CallOnceClosure> as Invoke<Ptr<once::CallOnceClosure>>: __invoke(__args: Self) = crate::src::copies::lib::type_traits::__invoke_call_once_closure);

#[cfg(feature = "v8")]
impl<const N: u8, const M: i32, const K: i32>
    InvokeTryEmitInlineSmiCompareClosure<Ptr<Label>, LabelDistance, LabelDistance>
    for Ptr<TryEmitInlineSmiCompareClosure_2<N, M, K>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<Label>, __args_3: LabelDistance) {
        __invoke_try_emit_inline_smi_compare_closure_2::<N, M, K>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<const N: u8, const M: i32, const K: i32>
    InvokeTryEmitInlineSmiCompareClosure<Ptr<Label>, LabelDistance, LabelDistance>
    for Ptr<TryEmitInlineSmiCompareClosure<N, M, K>>
where
    TryEmitInlineSmiCompareClosure<N, M, K>: baseline_compiler::Call,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<Label>, __args_3: LabelDistance) {
        __invoke_try_emit_inline_smi_compare_closure::<N, M, K>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(Ptr<CloneElementsOfFixedArrayClosure> as InvokeHandleReplacementFieldClosure<TNode<IntPtrT>, Ptr<CloneElementsOfFixedArrayClosure>, TNode<IntPtrT>, ()>: __invoke(__args: Self, __args_2: TNode<IntPtrT>) = __invoke_clone_elements_of_fixed_array_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure> as InvokeHandleReplacementFieldClosure<TNode<IntPtrT>, Ptr<GenerateCreateObjectFromSlowBoilerplateHelperImplClosure>, TNode<IntPtrT>, ()>: __invoke(__args: Self, __args_2: TNode<IntPtrT>) = __invoke_generate_create_object_from_slow_boilerplate_helper_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateArrayPrototypePushImplClosure> as InvokeHandleReplacementFieldClosure<TNode<JSAny>, Ptr<GenerateArrayPrototypePushImplClosure>, TNode<JSAny>, ()>: __invoke(__args: Self, __args_2: TNode<JSAny>) = __invoke_generate_array_prototype_push_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateAsyncGeneratorReturnImplClosure> as InvokeTestBodyClosure<TNode<NativeContext>, pair<TNode<JSFunction>, TNode<JSFunction>>, Ptr<GenerateAsyncGeneratorReturnImplClosure>, TNode<NativeContext>, 0>: __invoke(__args: Self, __args_2: TNode<NativeContext>) -> pair<TNode<JSFunction>, TNode<JSFunction>> = __invoke_generate_async_generator_return_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_3> as InvokeGenerateAsyncFromSyncIteratorMethodClosure_2: __invoke(__args: Self) -> TNode<ReadOnly<Undefined>> = __invoke_generate_async_from_sync_iterator_method_closure_generate_async_from_sync_iterator_method_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure_2> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<JSFunction>: __invoke(__args: Self) -> TNode<JSFunction> = __invoke_generate_async_from_sync_iterator_method_closure_generate_async_from_sync_iterator_method_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateAsyncFromSyncIteratorPrototypeNextImplClosure> as InvokeTestBodyClosure<TNode<JSReceiver>, TNode<Object>, Ptr<GenerateAsyncFromSyncIteratorPrototypeNextImplClosure>, TNode<JSReceiver>, 0>: __invoke(__args: Self, __args_2: TNode<JSReceiver>) -> TNode<Object> = __invoke_generate_async_from_sync_iterator_prototype_next_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure> as InvokeGenerateAsyncFromSyncIteratorPrototypeReturnImplClosure<TNode<NativeContext>, TNode<JSPromise>, TNode<JSReceiver>, Ptr<CodeAssemblerLabel>, Ptr<GenerateAsyncFromSyncIteratorPrototypeReturnImplClosure>>: __invoke(__args: Self, __args_2: TNode<NativeContext>, __args_3: TNode<JSPromise>, __args_4: TNode<JSReceiver>, __args_5: Ptr<CodeAssemblerLabel>) = __invoke_generate_async_from_sync_iterator_prototype_return_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure> as InvokeGenerateAsyncFromSyncIteratorPrototypeReturnImplClosure<TNode<NativeContext>, TNode<JSPromise>, TNode<JSReceiver>, Ptr<CodeAssemblerLabel>, Ptr<GenerateAsyncFromSyncIteratorPrototypeThrowImplClosure>>: __invoke(__args: Self, __args_2: TNode<NativeContext>, __args_3: TNode<JSPromise>, __args_4: TNode<JSReceiver>, __args_5: Ptr<CodeAssemblerLabel>) = __invoke_generate_async_from_sync_iterator_prototype_throw_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure> as InvokeTestBodyClosure<TNode<JSReceiver>, TNode<JSAny>, Ptr<AsyncFromSyncBuiltinsAssemblerGenerateAsyncFromSyncIteratorMethodClosure>, TNode<JSReceiver>, 0>: __invoke(__args: Self, __args_2: TNode<JSReceiver>) -> TNode<JSAny> = __invoke_generate_async_from_sync_iterator_method_closure_js_receiver);

#[cfg(feature = "builtins")]
impl<T: Copy> InvokeHashNodeClosure<TNode<JSAny>, Ptr<CallReceiverClosure<T>>, 0, (), ()>
    for Ptr<CallReceiverClosure<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> TNode<JSAny> { __invoke_call_receiver_closure::<T>(__args) }
}

#[cfg(feature = "builtins")]
impl<T: Copy>
    InvokeFindOrderedHashTableEntryForSmiKeyClosure<TNode<Object>, Ptr<CodeAssemblerLabel>, Ptr<CodeAssemblerLabel>>
    for Ptr<FindOrderedHashTableEntryForSmiKeyClosure<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: TNode<Object>,
        __args_3: Ptr<CodeAssemblerLabel>,
        __args_4: Ptr<CodeAssemblerLabel>,
    ) {
        __invoke_find_ordered_hash_table_entry_for_smi_key_closure::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "builtins")]
impl<T: Copy>
    InvokeFindOrderedHashTableEntryForSmiKeyClosure<TNode<Object>, Ptr<CodeAssemblerLabel>, Ptr<CodeAssemblerLabel>>
    for Ptr<FindOrderedHashTableEntryForStringKeyClosure<T>>
where
    T: CallValue,
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: TNode<Object>,
        __args_3: Ptr<CodeAssemblerLabel>,
        __args_4: Ptr<CodeAssemblerLabel>,
    ) {
        __invoke_find_ordered_hash_table_entry_for_string_key_closure::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "builtins")]
impl<T: Copy>
    InvokeFindOrderedHashTableEntryForSmiKeyClosure<TNode<Object>, Ptr<CodeAssemblerLabel>, Ptr<CodeAssemblerLabel>>
    for Ptr<FindOrderedHashTableEntryForHeapNumberKeyClosure<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: TNode<Object>,
        __args_3: Ptr<CodeAssemblerLabel>,
        __args_4: Ptr<CodeAssemblerLabel>,
    ) {
        __invoke_find_ordered_hash_table_entry_for_heap_number_key_closure::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "builtins")]
impl<T: Copy>
    InvokeFindOrderedHashTableEntryForSmiKeyClosure<TNode<Object>, Ptr<CodeAssemblerLabel>, Ptr<CodeAssemblerLabel>>
    for Ptr<FindOrderedHashTableEntryForBigIntKeyClosure<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: TNode<Object>,
        __args_3: Ptr<CodeAssemblerLabel>,
        __args_4: Ptr<CodeAssemblerLabel>,
    ) {
        __invoke_find_ordered_hash_table_entry_for_bigint_key_closure::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "builtins")]
impl<T: Copy>
    InvokeFindOrderedHashTableEntryForSmiKeyClosure<TNode<Object>, Ptr<CodeAssemblerLabel>, Ptr<CodeAssemblerLabel>>
    for Ptr<FindOrderedHashTableEntryForOtherKeyClosure<T>>
where
    T: CallValue_2,
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: TNode<Object>,
        __args_3: Ptr<CodeAssemblerLabel>,
        __args_4: Ptr<CodeAssemblerLabel>,
    ) {
        __invoke_find_ordered_hash_table_entry_for_other_key_closure::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "builtins")]
impl<U: Copy, T: Copy> InvokeTryEmitInlineSmiCompareClosure<TNode<U>, TNode<IntPtrT>, TNode<IntPtrT>>
    for Ptr<TransitionAndUpdateClosure<T, U>>
where
    TransitionAndUpdateClosure<T, U>: CallWithTable<U>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: TNode<U>, __args_3: TNode<IntPtrT>) {
        __invoke_transition_and_update_closure::<T, U>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(Ptr<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure> as InvokeHandleReplacementFieldClosure<TNode<IntPtrT>, Ptr<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure>, TNode<IntPtrT>, ()>: __invoke(__args: Self, __args_2: TNode<IntPtrT>) = __invoke_add_constructor_entries_from_fast_js_array_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2> as InvokeHandleReplacementFieldClosure<TNode<IntPtrT>, Ptr<BaseCollectionsAssemblerAddConstructorEntriesFromFastJSArrayClosure_2>, TNode<IntPtrT>, ()>: __invoke(__args: Self, __args_2: TNode<IntPtrT>) = __invoke_add_constructor_entries_from_fast_js_array_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<FindKeyIndexForInsertionClosure> as InvokeTryEmitInlineSmiCompareClosure<TNode<Object>, Ptr<CodeAssemblerLabel>, Ptr<CodeAssemblerLabel>>: __invoke(__args: Self, __args_2: TNode<Object>, __args_3: Ptr<CodeAssemblerLabel>) = __invoke_find_key_index_for_insertion_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<FindKeyIndexForKeyClosure> as InvokeTryEmitInlineSmiCompareClosure<TNode<Object>, Ptr<CodeAssemblerLabel>, Ptr<CodeAssemblerLabel>>: __invoke(__args: Self, __args_2: TNode<Object>, __args_3: Ptr<CodeAssemblerLabel>) = __invoke_find_key_index_for_key_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateWeakCollectionSetImplClosure> as InvokeFindOrderedHashTableEntryForSmiKeyClosure<TNode<EphemeronHashTable>, TNode<IntPtrT>, TNode<JSAny>>: __invoke(__args: Self, __args_2: TNode<EphemeronHashTable>, __args_3: TNode<IntPtrT>, __args_4: TNode<JSAny>) = __invoke_generate_weak_collection_set_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateWeakMapPrototypeGetOrInsertImplClosure> as InvokeFindOrderedHashTableEntryForSmiKeyClosure<TNode<EphemeronHashTable>, TNode<IntPtrT>, TNode<JSAny>>: __invoke(__args: Self, __args_2: TNode<EphemeronHashTable>, __args_3: TNode<IntPtrT>, __args_4: TNode<JSAny>) = __invoke_generate_weak_map_prototype_get_or_insert_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<LoadAndNormalizeFixedArrayElementClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure_2: __invoke(__args: Self) -> TNode<ReadOnly<Undefined>> = __invoke_load_and_normalize_fixed_array_element_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<AddConstructorEntriesFromSetClosure> as InvokeHandleReplacementFieldClosure<TNode<IntPtrT>, Ptr<AddConstructorEntriesFromSetClosure>, TNode<IntPtrT>, ()>: __invoke(__args: Self, __args_2: TNode<IntPtrT>) = __invoke_add_constructor_entries_from_set_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateConstructWithSpreadBaselineImplClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<FeedbackVector>: __invoke(__args: Self) -> TNode<FeedbackVector> = __invoke_generate_construct_with_spread_baseline_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateConstructWithSpreadWithFeedbackImplClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<FeedbackVector>: __invoke(__args: Self) -> TNode<FeedbackVector> = __invoke_generate_construct_with_spread_with_feedback_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateConstructForwardAllArgsBaselineImplClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<FeedbackVector>: __invoke(__args: Self) -> TNode<FeedbackVector> = __invoke_generate_construct_forward_all_args_baseline_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateConstructForwardAllArgsWithFeedbackImplClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<FeedbackVector>: __invoke(__args: Self) -> TNode<FeedbackVector> = __invoke_generate_construct_forward_all_args_with_feedback_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateConstructBaselineImplClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<FeedbackVector>: __invoke(__args: Self) -> TNode<FeedbackVector> = __invoke_generate_construct_baseline_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateConstructWithFeedbackImplClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<FeedbackVector>: __invoke(__args: Self) -> TNode<FeedbackVector> = __invoke_generate_construct_with_feedback_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure> as InvokeTryEmitInlineSmiCompareClosure<TNode<Name>, Ptr<function_3<TNode<Object>>>, function_3<TNode<Object>>>: __invoke(__args: Self, __args_2: TNode<Name>, __args_3: Ptr<function_3<TNode<Object>>>) = __invoke_set_or_copy_data_properties_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2> as InvokeTryEmitInlineSmiCompareClosure<TNode<Name>, Ptr<function_3<TNode<Object>>>, function_3<TNode<Object>>>: __invoke(__args: Self, __args_2: TNode<Name>, __args_3: Ptr<function_3<TNode<Object>>>) = __invoke_set_or_copy_data_properties_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GetPropertyAssemblerGenerateGetPropertyImplClosure> as InvokeGenerateGetPropertyImplClosure<Name, TNode<Name>>: __invoke(__args: Self, __args_2: TNode<JSAnyNotSmi>, __args_3: TNode<JSAnyNotSmi>, __args_4: TNode<Map>, __args_5: TNode<Int32T>, __args_6: TNode<Name>, __args_7: Ptr<CodeAssemblerLabel>, __args_8: Ptr<CodeAssemblerLabel>) = __invoke_generate_get_property_impl_closure_name);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GetPropertyAssemblerGenerateGetPropertyImplClosure_2> as InvokeGenerateGetPropertyImplClosure<IntPtrT, TNode<IntPtrT>>: __invoke(__args: Self, __args_2: TNode<JSAnyNotSmi>, __args_3: TNode<JSAnyNotSmi>, __args_4: TNode<Map>, __args_5: TNode<Int32T>, __args_6: TNode<IntPtrT>, __args_7: Ptr<CodeAssemblerLabel>, __args_8: Ptr<CodeAssemblerLabel>) = __invoke_generate_get_property_impl_closure_int_ptr_t);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure> as InvokeGenerateGetPropertyImplClosure<Name, TNode<Name>>: __invoke(__args: Self, __args_2: TNode<JSAnyNotSmi>, __args_3: TNode<JSAnyNotSmi>, __args_4: TNode<Map>, __args_5: TNode<Int32T>, __args_6: TNode<Name>, __args_7: Ptr<CodeAssemblerLabel>, __args_8: Ptr<CodeAssemblerLabel>) = __invoke_generate_get_property_with_receiver_impl_closure_name);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2> as InvokeGenerateGetPropertyImplClosure<IntPtrT, TNode<IntPtrT>>: __invoke(__args: Self, __args_2: TNode<JSAnyNotSmi>, __args_3: TNode<JSAnyNotSmi>, __args_4: TNode<Map>, __args_5: TNode<Int32T>, __args_6: TNode<IntPtrT>, __args_7: Ptr<CodeAssemblerLabel>, __args_8: Ptr<CodeAssemblerLabel>) = __invoke_generate_get_property_with_receiver_impl_closure_int_ptr_t);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateWasmStringToLowerCaseIntlImplClosure> as InvokeHandleReplacementFieldClosure<TNode<JSAny>, Ptr<GenerateWasmStringToLowerCaseIntlImplClosure>, TNode<JSAny>, ()>: __invoke(__args: Self, __args_2: TNode<JSAny>) = __invoke_generate_wasm_string_to_lower_case_intl_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateStringToLowerCaseIntlImplClosure> as InvokeHandleReplacementFieldClosure<TNode<JSAny>, Ptr<GenerateStringToLowerCaseIntlImplClosure>, TNode<JSAny>, ()>: __invoke(__args: Self, __args_2: TNode<JSAny>) = __invoke_generate_string_to_lower_case_intl_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<RunPromiseHookClosure> as InvokeRunPromiseHookClosure: __invoke(__args: Self) -> CodeAssemblerCheckedNode<Object, true> = __invoke_run_promise_hook_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateAddLhsIsStringConstantInternalizeTrampolineImplClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<FeedbackVector>: __invoke(__args: Self) -> TNode<FeedbackVector> = __invoke_generate_add_lhs_is_string_constant_internalize_trampoline_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateAddRhsIsStringConstantInternalizeTrampolineImplClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<FeedbackVector>: __invoke(__args: Self) -> TNode<FeedbackVector> = __invoke_generate_add_rhs_is_string_constant_internalize_trampoline_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateAddLhsIsStringConstantInternalizeWithFeedbackImplClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<FeedbackVector>: __invoke(__args: Self) -> TNode<FeedbackVector> = __invoke_generate_add_lhs_is_string_constant_internalize_with_feedback_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateAddRhsIsStringConstantInternalizeWithFeedbackImplClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<FeedbackVector>: __invoke(__args: Self) -> TNode<FeedbackVector> = __invoke_generate_add_rhs_is_string_constant_internalize_with_feedback_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateAddLhsIsStringConstantInternalizeBaselineImplClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<FeedbackVector>: __invoke(__args: Self) -> TNode<FeedbackVector> = __invoke_generate_add_lhs_is_string_constant_internalize_baseline_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateAddRhsIsStringConstantInternalizeBaselineImplClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<FeedbackVector>: __invoke(__args: Self) -> TNode<FeedbackVector> = __invoke_generate_add_rhs_is_string_constant_internalize_baseline_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<ObjectToStringAssemblerGenerateObjectToStringImplClosure> as InvokeGenerateObjectToStringImplClosure: __invoke(__args: Self) -> TNode<ReadOnly<InternalizedString>> = __invoke_generate_object_to_string_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<ObjectToStringAssemblerGenerateObjectToStringImplClosure_2> as InvokeGenerateObjectToStringImplClosure: __invoke(__args: Self) -> TNode<ReadOnly<InternalizedString>> = __invoke_generate_object_to_string_impl_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<ObjectToStringAssemblerGenerateObjectToStringImplClosure_3> as InvokeGenerateObjectToStringImplClosure: __invoke(__args: Self) -> TNode<ReadOnly<InternalizedString>> = __invoke_generate_object_to_string_impl_closure_3);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateObjectAssignImplClosure> as InvokeHandleReplacementFieldClosure<TNode<JSAny>, Ptr<GenerateObjectAssignImplClosure>, TNode<JSAny>, ()>: __invoke(__args: Self, __args_2: TNode<JSAny>) = __invoke_generate_object_assign_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure_3> as InvokeGenerateObjectToStringImplClosure: __invoke(__args: Self) -> TNode<ReadOnly<InternalizedString>> = __invoke_regexp_initialize_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<String>: __invoke(__args: Self) -> TNode<String> = __invoke_regexp_initialize_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure_4> as InvokeGenerateObjectToStringImplClosure: __invoke(__args: Self) -> TNode<ReadOnly<InternalizedString>> = __invoke_regexp_initialize_closure_3);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<RegExpBuiltinsAssemblerRegExpInitializeClosure_2> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<String>: __invoke(__args: Self) -> TNode<String> = __invoke_regexp_initialize_closure_4);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<RegExpMatchGlobalClosure> as InvokeHandleReplacementFieldClosure<Ptr<FlatSubject>, Ptr<RegExpMatchGlobalClosure>, Ptr<FlatSubject>, ()>: __invoke(__args: Self, __args_2: Ptr<FlatSubject>) = __invoke_regexp_match_global_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<ReplaceMatchesClosure> as InvokeHandleReplacementFieldClosure<Ptr<FlatSubject>, Ptr<ReplaceMatchesClosure>, Ptr<FlatSubject>, ()>: __invoke(__args: Self, __args_2: Ptr<FlatSubject>) = __invoke_replace_matches_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<ConstructNewResultFromMatchInfoClosure> as InvokeHandleReplacementFieldClosure<Ptr<FlatSubject>, Ptr<ConstructNewResultFromMatchInfoClosure>, Ptr<FlatSubject>, ()>: __invoke(__args: Self, __args_2: Ptr<FlatSubject>) = __invoke_construct_new_result_from_match_info_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure> as InvokeHandleReplacementFieldClosure<TNode<JSAny>, Ptr<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure>, TNode<JSAny>, ()>: __invoke(__args: Self, __args_2: TNode<JSAny>) = __invoke_generate_string_from_char_code_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2> as InvokeHandleReplacementFieldClosure<TNode<JSAny>, Ptr<StringFromCharCodeAssemblerGenerateStringFromCharCodeImplClosure_2>, TNode<JSAny>, ()>: __invoke(__args: Self, __args_2: TNode<JSAny>) = __invoke_generate_string_from_char_code_impl_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateStringPrototypeReplaceImplClosure> as InvokeHandleReplacementFieldClosure<TNode<Object>, Ptr<GenerateStringPrototypeReplaceImplClosure>, TNode<Object>, ()>: __invoke(__args: Self, __args_2: TNode<Object>) = __invoke_generate_string_prototype_replace_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateStringPrototypeMatchAllImplClosure> as InvokeHandleReplacementFieldClosure<TNode<Object>, Ptr<GenerateStringPrototypeMatchAllImplClosure>, TNode<Object>, ()>: __invoke(__args: Self, __args_2: TNode<Object>) = __invoke_generate_string_prototype_match_all_impl_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateStringPrototypeSplitImplClosure> as InvokeHandleReplacementFieldClosure<TNode<Object>, Ptr<GenerateStringPrototypeSplitImplClosure>, TNode<Object>, ()>: __invoke(__args: Self, __args_2: TNode<Object>) = __invoke_generate_string_prototype_split_impl_closure);

#[cfg(feature = "builtins")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<TNode<IntPtrT>, Ptr<CopyStringCharactersClosure<T>>, TNode<IntPtrT>, ()>
    for Ptr<CopyStringCharactersClosure<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: TNode<IntPtrT>) {
        __invoke_copy_string_characters_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "builtins")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<TNode<IntPtrT>, Ptr<AllocAndCopyStringCharactersClosure<T>>, TNode<IntPtrT>, ()>
    for Ptr<AllocAndCopyStringCharactersClosure<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: TNode<IntPtrT>) {
        __invoke_alloc_and_copy_string_characters_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(Ptr<AllocateConsStringClosure> as InvokeAllocateConsStringClosure: __invoke(__args: Self) -> TNode<ReadOnly<Map>> = __invoke_allocate_cons_string_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<AllocateConsStringClosure_2> as InvokeAllocateConsStringClosure: __invoke(__args: Self) -> TNode<ReadOnly<Map>> = __invoke_allocate_cons_string_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<SetupBuiltinsInternalClosure> as InvokeTryEmitInlineSmiCompareClosure<Builtin, Handle_2<Code>, Handle_2<Code>>: __invoke(__args: Self, __args_2: Builtin, __args_3: Handle_2<Code>) = __invoke_setup_builtins_internal_closure);

#[cfg(feature = "builtins")]
impl InvokeHandleReplacementFieldClosure<TNode<IntPtrT>, Ptr<FastCloneJSObjectClosure>, TNode<IntPtrT>, ()>
    for Ptr<FastCloneJSObjectClosure>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: TNode<IntPtrT>) {
        __invoke_fast_clone_js_object_closure(__args, __args_2)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(Ptr<CodeStubAssemblerToNumberInlineClosure_2> as InvokeRunPromiseHookClosure: __invoke(__args: Self) -> CodeAssemblerCheckedNode<Object, true> = __invoke_to_number_inline_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<CodeStubAssemblerToNumberInlineClosure> as InvokeRunPromiseHookClosure: __invoke(__args: Self) -> CodeAssemblerCheckedNode<Object, true> = __invoke_to_number_inline_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<CodeStubAssemblerToLengthInlineClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<Smi>: __invoke(__args: Self) -> TNode<Smi> = __invoke_to_length_inline_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<CodeStubAssemblerToLengthInlineClosure_2> as InvokeRunPromiseHookClosure: __invoke(__args: Self) -> CodeAssemblerCheckedNode<Object, true> = __invoke_to_length_inline_closure_2);

#[cfg(feature = "builtins")]
impl<T: Copy, U: Copy>
    InvokeHandleReplacementFieldClosure<TNode<IntPtrT>, Ptr<LookupLinearClosure<T>>, TNode<IntPtrT>, U>
    for Ptr<LookupLinearClosure<T>>
where
    TNode<Object>: New<TNode<T>, T>,
    U: OffsetOfDataStart_2<T>,
    T: code_stub_assembler::CallValue,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: TNode<IntPtrT>) {
        __invoke_lookup_linear_closure::<T, U>(__args, __args_2)
    }
}

#[cfg(feature = "builtins")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<TNode<IntPtrT>, Ptr<BuildFastArrayForEachClosure<T>>, TNode<IntPtrT>, ()>
    for Ptr<BuildFastArrayForEachClosure<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: TNode<IntPtrT>) {
        __invoke_build_fast_array_for_each_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateBinaryOpAndTryPatchCodeClosure> as InvokeHandleReplacementFieldClosure<TNode<Smi>, Ptr<GenerateBinaryOpAndTryPatchCodeClosure>, TNode<Smi>, ()>: __invoke(__args: Self, __args_2: TNode<Smi>) = __invoke_generate_binary_op_and_try_patch_code_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateUnaryOpAndTryPatchCodeClosure> as InvokeHandleReplacementFieldClosure<TNode<Smi>, Ptr<GenerateUnaryOpAndTryPatchCodeClosure>, TNode<Smi>, ()>: __invoke(__args: Self, __args_2: TNode<Smi>) = __invoke_generate_unary_op_and_try_patch_code_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<CheckClosure> as InvokeTryEmitInlineSmiCompareClosure<Ptr<CodeAssemblerLabel>, Ptr<CodeAssemblerLabel>, Ptr<CodeAssemblerLabel>>: __invoke(__args: Self, __args_2: Ptr<CodeAssemblerLabel>, __args_3: Ptr<CodeAssemblerLabel>) = __invoke_check_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<CodeStubAssemblerHasPropertyClosure_2> as InvokeGenerateGetPropertyImplClosure<Name, TNode<Name>>: __invoke(__args: Self, __args_2: TNode<JSAnyNotSmi>, __args_3: TNode<JSAnyNotSmi>, __args_4: TNode<Map>, __args_5: TNode<Int32T>, __args_6: TNode<Name>, __args_7: Ptr<CodeAssemblerLabel>, __args_8: Ptr<CodeAssemblerLabel>) = __invoke_has_property_closure_name);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<CodeStubAssemblerHasPropertyClosure> as InvokeGenerateGetPropertyImplClosure<IntPtrT, TNode<IntPtrT>>: __invoke(__args: Self, __args_2: TNode<JSAnyNotSmi>, __args_3: TNode<JSAnyNotSmi>, __args_4: TNode<Map>, __args_5: TNode<Int32T>, __args_6: TNode<IntPtrT>, __args_7: Ptr<CodeAssemblerLabel>, __args_8: Ptr<CodeAssemblerLabel>) = __invoke_has_property_closure_int_ptr_t);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GetResultValueForHoleClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure_2: __invoke(__args: Self) -> TNode<ReadOnly<Undefined>> = __invoke_get_result_value_for_hole_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<CallIteratorNextClosure> as InvokeRunPromiseHookClosure: __invoke(__args: Self) -> CodeAssemblerCheckedNode<Object, true> = __invoke_call_iterator_next_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<ForOfNextHelperClosure> as InvokeRunPromiseHookClosure: __invoke(__args: Self) -> CodeAssemblerCheckedNode<Object, true> = __invoke_for_of_next_helper_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<CodeStubAssemblerLoadFastPropertiesClosure_2> as InvokeRunPromiseHookClosure: __invoke(__args: Self) -> CodeAssemblerCheckedNode<Object, true> = __invoke_load_fast_properties_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<CodeStubAssemblerLoadMapBackPointerClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<HeapObject>: __invoke(__args: Self) -> TNode<HeapObject> = __invoke_load_map_back_pointer_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<CodeStubAssemblerLoadMapBackPointerClosure_2> as InvokeGenerateAsyncFromSyncIteratorMethodClosure_2: __invoke(__args: Self) -> TNode<ReadOnly<Undefined>> = __invoke_load_map_back_pointer_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2> as InvokeGenerateAsyncFromSyncIteratorMethodClosure_2: __invoke(__args: Self) -> TNode<ReadOnly<Undefined>> = __invoke_get_function_context_slot_initial_value_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<BuildAppendJSArrayClosure> as InvokeHandleReplacementFieldClosure<TNode<JSAny>, Ptr<BuildAppendJSArrayClosure>, TNode<JSAny>, ()>: __invoke(__args: Self, __args_2: TNode<JSAny>) = __invoke_build_append_js_array_closure);

#[cfg(feature = "builtins")]
impl<T: Copy> Invoke<Ptr<ExtractToFixedArrayClosure<T>>> for Ptr<ExtractToFixedArrayClosure<T>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) { __invoke_extract_to_fixed_array_closure::<T>(__args) }
}

#[cfg(feature = "builtins")]
rt::forward!(Ptr<CopyToFixedArrayWithHolesClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<ReadOnly<FixedArray>>: __invoke(__args: Self) -> TNode<ReadOnly<FixedArray>> = __invoke_copy_to_fixed_array_with_holes_closure);

#[cfg(feature = "builtins")]
impl<T: Copy> InvokeTryEmitInlineSmiCompareClosure<MachineRepresentation, TNode<IntPtrT>, TNode<IntPtrT>>
    for Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: MachineRepresentation, __args_3: TNode<IntPtrT>) {
        __invoke_fill_fixed_array_with_value_closure_machine_representation::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "builtins")]
impl<T: Copy> InvokeTryEmitInlineSmiCompareClosure<TNode<HeapObject>, TNode<IntPtrT>, TNode<IntPtrT>>
    for Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_2<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: TNode<HeapObject>, __args_3: TNode<IntPtrT>) {
        __invoke_fill_fixed_array_with_value_closure_heap_object::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "builtins")]
impl<T: Copy> InvokeTryEmitInlineSmiCompareClosure<TNode<HeapObject>, TNode<IntPtrT>, TNode<IntPtrT>>
    for Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_3<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: TNode<HeapObject>, __args_3: TNode<IntPtrT>) {
        __invoke_fill_fixed_array_with_value_closure_heap_object_2::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "builtins")]
impl<T: Copy> InvokeTryEmitInlineSmiCompareClosure<TNode<HeapObject>, TNode<IntPtrT>, TNode<IntPtrT>>
    for Ptr<CodeStubAssemblerFillFixedArrayWithValueClosure_4<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: TNode<HeapObject>, __args_3: TNode<IntPtrT>) {
        __invoke_fill_fixed_array_with_value_closure_heap_object_3::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(Ptr<MoveElementsClosure> as InvokeTryEmitInlineSmiCompareClosure<TNode<HeapObject>, TNode<IntPtrT>, TNode<IntPtrT>>: __invoke(__args: Self, __args_2: TNode<HeapObject>, __args_3: TNode<IntPtrT>) = __invoke_move_elements_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<CopyRangeClosureSmi> as InvokeHandleReplacementFieldClosure<TNode<IntPtrT>, Ptr<CopyRangeClosureSmi>, TNode<IntPtrT>, ()>: __invoke(__args: Self, __args_2: TNode<IntPtrT>) = __invoke_copy_range_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<CopyRangeClosureObject> as InvokeHandleReplacementFieldClosure<TNode<IntPtrT>, Ptr<CopyRangeClosureObject>, TNode<IntPtrT>, ()>: __invoke(__args: Self, __args_2: TNode<IntPtrT>) = __invoke_copy_range_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<CodeStubAssemblerIsPrototypeTypedArrayPrototypeClosure_2> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<JSPrototype>: __invoke(__args: Self) -> TNode<JSPrototype> = __invoke_is_prototype_typed_array_prototype_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LogicalAnyClosureBoolT> as InvokeHashNodeClosure<TNode<BoolT>, Ptr<LogicalAnyClosureBoolT>, 0, (), ()>: __invoke(__args: Self) -> TNode<BoolT> = __invoke_logical_any_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LogicalAnyClosure> as InvokeHashNodeClosure<TNode<BoolT>, Ptr<LogicalAnyClosure>, 0, (), ()>: __invoke(__args: Self) -> TNode<BoolT> = __invoke_logical_any_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LogicalAnyClosureTestBodyClosure> as InvokeHashNodeClosure<TNode<BoolT>, Ptr<LogicalAnyClosureTestBodyClosure>, 0, (), ()>: __invoke(__args: Self) -> TNode<BoolT> = __invoke_logical_any_closure_3);

#[cfg(feature = "builtins")]
impl<T: Copy> InvokeHashNodeClosure<TNode<T>, Ptr<SelectConstantClosure<T>>, 0, (), ()>
    for Ptr<SelectConstantClosure<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> TNode<T> { __invoke_select_constant_closure::<T>(__args) }
}

#[cfg(feature = "builtins")]
impl<T: Copy> InvokeHashNodeClosure<TNode<T>, Ptr<SelectConstantClosure_2<T>>, 0, (), ()>
    for Ptr<SelectConstantClosure_2<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> TNode<T> { __invoke_select_constant_closure_2::<T>(__args) }
}

#[cfg(feature = "builtins")]
rt::forward!(Ptr<TaggedToWord32OrBigIntImplClosure> as InvokeHashNodeClosure<V<Word32>, Ptr<TaggedToWord32OrBigIntImplClosure>, 0, (), ()>: __invoke(__args: Self) -> V<Word32> = __invoke_tagged_to_word32_or_bigint_impl_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<InstructionSchedulerScheduleClosure_2> as InvokeScheduleClosure: __invoke(__args: Self, __args_2: Ptr<Instruction>) = __invoke_schedule_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<InstructionSchedulerScheduleClosure_3> as InvokeScheduleClosure: __invoke(__args: Self, __args_2: Ptr<Instruction>) = __invoke_schedule_closure_3);

#[cfg(feature = "v8")]
impl InvokeOnAddedClosure<CaseInfo, CaseInfo, Ptr<CaseInfo>, Ptr<CaseInfo>> for Ptr<CasesSortedByValueClosure> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: CaseInfo, __args_3: CaseInfo) -> bool {
        __invoke_cases_sorted_by_value_closure(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(RpoNumber as algorithm::Invoke<RpoNumber, Ptr<RpoNumber>>: __invoke(__args: impl Fn(RpoNumber) -> bool + Copy, __args_2: Self) -> bool = __invoke_rpo_number);

#[cfg(feature = "v8")]
impl InvokeTargetFlagEntry<LifetimePosition, Ptr<UseInterval>, Ptr<LifetimePosition>> for UseInterval {
    #[inline(always)]
    unsafe fn __invoke(
        __args: impl Fn(UseInterval, LifetimePosition) -> bool + Copy,
        __args_2: Self,
        __args_3: LifetimePosition,
    ) -> bool {
        __invoke_lifetime_position(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(InactiveLiveRange as algorithm::Invoke<InactiveLiveRange, Ptr<InactiveLiveRange>>: __invoke(__args: impl Fn(InactiveLiveRange) -> bool + Copy, __args_2: Self) -> bool = __invoke_inactive_live_range);
#[cfg(feature = "v8")]
rt::forward!(LifetimePosition as InvokeTargetFlagEntry<UseInterval, Ptr<LifetimePosition>, Ptr<UseInterval>>: __invoke(__args: impl Fn(LifetimePosition, UseInterval) -> bool + Copy, __args_2: Self, __args_3: UseInterval) -> bool = crate::src::copies::lib::type_traits::__invoke_lifetime_position);
#[cfg(feature = "v8")]
rt::forward!(ActiveLiveRange as algorithm::Invoke<ActiveLiveRange, Ptr<ActiveLiveRange>>: __invoke(__args: impl Fn(ActiveLiveRange) -> bool + Copy, __args_2: Self) -> bool = __invoke_active_live_range);
#[cfg(feature = "v8")]
rt::forward!(BlockStart as InvokeTargetFlagEntry<LifetimePosition, Ptr<BlockStart>, Ptr<LifetimePosition>>: __invoke(__args: impl Fn(BlockStart, LifetimePosition) -> bool + Copy, __args_2: Self, __args_3: LifetimePosition) -> bool = __invoke_block_start);
#[cfg(feature = "v8")]
rt::forward!(Ptr<EscapeAnalysisClosure> as InvokeTryEmitInlineSmiCompareClosure<Ptr<node::Node>, Ptr<EffectGraphReducerReduction>, Ptr<EffectGraphReducerReduction>>: __invoke(__args: Self, __args_2: Ptr<node::Node>, __args_3: Ptr<EffectGraphReducerReduction>) = __invoke_escape_analysis_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MaybeRabGsabClosure> as InvokeAllOfClosure<ElementsKind, Ptr<ElementsKind>>: __invoke(__args: Self, __args_2: ElementsKind) -> bool = __invoke_maybe_rab_gsab_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<TryComputeStaticElementShiftClosure> as InvokeAllOfClosure<ElementsKind, Ptr<ElementsKind>>: __invoke(__args: Self, __args_2: ElementsKind) -> bool = __invoke_try_compute_static_element_shift_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<TryComputeStaticElementSizeClosure> as InvokeAllOfClosure<ElementsKind, Ptr<ElementsKind>>: __invoke(__args: Self, __args_2: ElementsKind) -> bool = __invoke_try_compute_static_element_size_closure);

#[cfg(feature = "v8")]
impl<T: Copy> algorithm::Invoke<MapRef, T> for MapRef {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(MapRef) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_closure_2(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<ReduceStringPrototypeSubstringClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<Smi>: __invoke(__args: Self) -> TNode<Smi> = __invoke_reduce_string_prototype_substring_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ReduceStringPrototypeSliceClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<Smi>: __invoke(__args: Self) -> TNode<Smi> = __invoke_reduce_string_prototype_slice_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure> as InvokeTestBodyClosure<TNode<Number>, TNode<Number>, Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure>, TNode<Number>, 0>: __invoke(__args: Self, __args_2: TNode<Number>) -> TNode<Number> = __invoke_reduce_array_prototype_reduce_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2> as InvokeTestBodyClosure<TNode<Number>, TNode<Boolean>, Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2>, TNode<Number>, 0>: __invoke(__args: Self, __args_2: TNode<Number>) -> TNode<Boolean> = __invoke_reduce_array_prototype_reduce_closure_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3> as InvokeTestBodyClosure<TNode<Number>, TNode<Number>, Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3>, TNode<Number>, 0>: __invoke(__args: Self, __args_2: TNode<Number>) -> TNode<Number> = __invoke_reduce_array_prototype_reduce_closure_3);
#[cfg(feature = "v8")]
rt::forward!(Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4> as InvokeTestBodyClosure<TNode<Number>, TNode<Boolean>, Ptr<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4>, TNode<Number>, 0>: __invoke(__args: Self, __args_2: TNode<Number>) -> TNode<Boolean> = __invoke_reduce_array_prototype_reduce_closure_4);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ReduceArrayPrototypeIndexOfIncludesClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<Smi>: __invoke(__args: Self) -> TNode<Smi> = __invoke_reduce_array_prototype_index_of_includes_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<JSCallReducerAssemblerForZeroUntilClosure> as InvokeTestBodyClosure<TNode<Number>, TNode<Boolean>, Ptr<JSCallReducerAssemblerForZeroUntilClosure>, TNode<Number>, 0>: __invoke(__args: Self, __args_2: TNode<Number>) -> TNode<Boolean> = __invoke_for_zero_until_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<JSCallReducerAssemblerForZeroUntilClosure_2> as InvokeTestBodyClosure<TNode<Number>, TNode<Number>, Ptr<JSCallReducerAssemblerForZeroUntilClosure_2>, TNode<Number>, 0>: __invoke(__args: Self, __args_2: TNode<Number>) -> TNode<Number> = __invoke_for_zero_until_closure_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<JSCallReducerAssemblerFor1ZeroUntilClosure> as InvokeTestBodyClosure<TNode<Number>, TNode<Boolean>, Ptr<JSCallReducerAssemblerFor1ZeroUntilClosure>, TNode<Number>, 0>: __invoke(__args: Self, __args_2: TNode<Number>) -> TNode<Boolean> = __invoke_for1_zero_until_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<JSCallReducerAssemblerFor1ZeroUntilClosure_2> as InvokeTestBodyClosure<TNode<Number>, TNode<Number>, Ptr<JSCallReducerAssemblerFor1ZeroUntilClosure_2>, TNode<Number>, 0>: __invoke(__args: Self, __args_2: TNode<Number>) -> TNode<Number> = __invoke_for1_zero_until_closure_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<JSCallReducerAssemblerClosure> as InvokeHandleReplacementFieldClosure<Ptr<node::Node>, Ptr<JSCallReducerAssemblerClosure>, Ptr<node::Node>, ()>: __invoke(__args: Self, __args_2: Ptr<node::Node>) = __invoke_js_call_reducer_assembler_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure> as InvokeHandleReplacementFieldClosure<Ptr<node::Node>, Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure>, Ptr<node::Node>, ()>: __invoke(__args: Self, __args_2: Ptr<node::Node>) = __invoke_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2> as InvokeHandleReplacementFieldClosure<Ptr<node::Node>, Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2>, Ptr<node::Node>, ()>: __invoke(__args: Self, __args_2: Ptr<node::Node>) = __invoke_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3> as InvokeHandleReplacementFieldClosure<Ptr<node::Node>, Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3>, Ptr<node::Node>, ()>: __invoke(__args: Self, __args_2: Ptr<node::Node>) = __invoke_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_3);
#[cfg(feature = "v8")]
rt::forward!(Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4> as InvokeHandleReplacementFieldClosure<Ptr<node::Node>, Ptr<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4>, Ptr<node::Node>, ()>: __invoke(__args: Self, __args_2: Ptr<node::Node>) = __invoke_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_4);

#[cfg(feature = "v8")]
impl<T: Copy> InvokeHashValueClosure<T, usize, Ptr<T>> for Ptr<HashValueClosure>
where
    HashValueClosure: CallWithHint<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T) -> usize { __invoke_hash_value_closure::<T>(__args, __args_2) }
}

#[cfg(feature = "v8")]
impl<T: Copy> InvokeHashValueClosure<T, bool, Ptr<T>> for Ptr<BuildDeoptIfFeedbackIsInsufficientClosure>
where
    BuildDeoptIfFeedbackIsInsufficientClosure: CallWithMonostate<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T) -> bool {
        __invoke_build_deopt_if_feedback_is_insufficient_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<JSTypedLoweringReduceJSLoadContextClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<Number>: __invoke(__args: Self) -> TNode<Number> = __invoke_reduce_js_load_context_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<JSTypedLoweringReduceJSLoadContextClosure_2> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<Number>: __invoke(__args: Self) -> TNode<Number> = __invoke_reduce_js_load_context_closure_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MapInferenceAllOfInstanceTypesUnsafeClosure> as InvokeAllOfClosure<MapRef, MapRef>: __invoke(__args: Self, __args_2: MapRef) -> bool = __invoke_all_of_instance_types_unsafe_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<AnyOfInstanceTypesUnsafeClosure> as InvokeFindGenericClosure<MapRef, MapRef>: __invoke(__args: Self, __args_2: MapRef) -> bool = __invoke_any_of_instance_types_unsafe_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NewCSLinkageCodeStubBuiltinCompilationJobClosure> as InvokeTestBodyClosure<Ptr<Zone>, Ptr<CallDescriptor>, Ptr<NewCSLinkageCodeStubBuiltinCompilationJobClosure>, Ptr<Zone>, 0>: __invoke(__args: Self, __args_2: Ptr<Zone>) -> Ptr<CallDescriptor> = __invoke_new_cs_linkage_code_stub_builtin_compilation_job_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NewJSLinkageCodeStubBuiltinCompilationJobClosure> as InvokeTestBodyClosure<Ptr<Zone>, Ptr<CallDescriptor>, Ptr<NewJSLinkageCodeStubBuiltinCompilationJobClosure>, Ptr<Zone>, 0>: __invoke(__args: Self, __args_2: Ptr<Zone>) -> Ptr<CallDescriptor> = __invoke_new_js_linkage_code_stub_builtin_compilation_job_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NewBytecodeHandlerCompilationJobClosure> as InvokeTestBodyClosure<Ptr<Zone>, Ptr<CallDescriptor>, Ptr<NewBytecodeHandlerCompilationJobClosure>, Ptr<Zone>, 0>: __invoke(__args: Self, __args_2: Ptr<Zone>) -> Ptr<CallDescriptor> = __invoke_new_bytecode_handler_compilation_job_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NewBytecodeHandlerCompilationJobTSAClosure> as InvokeTestBodyClosure<Ptr<Zone>, Ptr<CallDescriptor>, Ptr<NewBytecodeHandlerCompilationJobTSAClosure>, Ptr<Zone>, 0>: __invoke(__args: Self, __args_2: Ptr<Zone>) -> Ptr<CallDescriptor> = __invoke_new_bytecode_handler_compilation_job_tsa_closure);

#[cfg(feature = "v8")]
impl<V: Copy, W: Copy, T: Copy, U: Copy, X: Copy, Y: Copy>
    InvokeResolveAllClosure<V, TupleV<index::V<W>>, ResolveAllClosure<T, U>, Ptr<X>, Y, 0, 0, 0>
    for Ptr<ResolveAllClosure<T, U>>
where
    ResolveAllClosure<T, U>: CallWithArgsBigint<V, W, X, Y>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: V) -> TupleV<index::V<W>> {
        __invoke_resolve_all_closure::<T, U, V, W, X, Y>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    InvokeI32<
        ConstOrV<Word32, u32>,
        ConstOrV<Word32, u32>,
        TupleVV<V<Word32>>,
        Ptr<ConstOrV<Word32, u32>>,
        Ptr<ConstOrV<Word32, u32>>,
        0,
        U,
    > for Ptr<ResolveAllClosure<T, TupleWord32ConstOrV>>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>,
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: Ptr<ConstOrV<Word32, u32>>,
        __args_3: Ptr<ConstOrV<Word32, u32>>,
    ) -> TupleVV<V<Word32>> {
        __invoke_resolve_all_closure_word32::<T, U>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> InvokeHashNodeClosure<tuple_0, ResolveAllClosure<T, tuple_0>, 0, (), ()>
    for Ptr<ResolveAllClosure<T, tuple_0>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> tuple_0 { __invoke_resolve_all_closure_resolve_all_closure::<T>(__args) }
}

#[cfg(feature = "v8")]
impl InvokeTargetFlagEntry<Ptr<Block>, Ptr<OpIndex>, Ptr<Ptr<Block>>> for OpIndex {
    #[inline(always)]
    unsafe fn __invoke(
        __args: impl Fn(OpIndex, Ptr<Block>) -> bool + Copy,
        __args_2: Self,
        __args_3: Ptr<Block>,
    ) -> bool {
        __invoke_op_index_block(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl InvokeFlushNodesToBlockClosure<SwitchOpCase, Ptr<SwitchOpCase>> for Ptr<ReduceInputGraphBranchClosure> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: SwitchOpCase, __args_3: SwitchOpCase) -> bool {
        __invoke_reduce_input_graph_branch_closure(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V_2: Copy, W: Copy> InvokeHashNodeClosure<V<Word32>, Ptr<ReduceNewArrayClosure<T, U>>, 0, V_2, W>
    for Ptr<ReduceNewArrayClosure<T, U>>
where
    MachineLoweringReducer<T>: Asm_2<U>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V_2>>>>:
        ReduceIfReachableConstant<usize> + ReduceIfReachableComparison<V<Word64>, WordRepresentation>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> V<Word32> { __invoke_reduce_new_array_closure::<T, U, V_2, W>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V_2: Copy, W: Copy>
    InvokeHashNodeClosure<V<Word32>, Ptr<ReduceDoubleArrayMinMaxClosure<T, U>>, 0, V_2, W>
    for Ptr<ReduceDoubleArrayMinMaxClosure<T, U>>
where
    MachineLoweringReducer<T>: Asm_2<U>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V_2>>>>:
        ReduceIfReachableConstant<usize> + ReduceIfReachableComparison<V<Word64>, WordRepresentation>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> V<Word32> {
        __invoke_reduce_double_array_min_max_closure::<T, U, V_2, W>(__args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V_2: Copy, W: Copy>
    InvokeHashNodeClosure<V<Word32>, Ptr<MachineLoweringReducerCreateSubstringClosure<T, U>>, 0, V_2, W>
    for Ptr<MachineLoweringReducerCreateSubstringClosure<T, U>>
where
    MachineLoweringReducer<T>: Asm_2<U>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V_2>>>>:
        ReduceIfReachableConstant<usize> + ReduceIfReachableComparison<V<Word64>, WordRepresentation>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> V<Word32> { __invoke_create_substring_closure::<T, U, V_2, W>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V_2: Copy, W: Copy>
    InvokeHashNodeClosure<V<Word32>, Ptr<MachineLoweringReducerCreateSubstringClosure_2<T, U>>, 0, V_2, W>
    for Ptr<MachineLoweringReducerCreateSubstringClosure_2<T, U>>
where
    MachineLoweringReducer<T>: Asm_2<U>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V_2>>>>:
        ReduceIfReachableConstant<usize> + ReduceIfReachableComparison<V<Word64>, WordRepresentation>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> V<Word32> { __invoke_create_substring_closure_2::<T, U, V_2, W>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V_2: Copy, W: Copy>
    InvokeHashNodeClosure<V<Word32>, Ptr<ReduceStringLocaleCompareIntlClosure<T, U>>, 0, V_2, W>
    for Ptr<ReduceStringLocaleCompareIntlClosure<T, U>>
where
    MachineLoweringReducer<T>: Asm_2<U>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V_2>>>>:
        ReduceIfReachableConstant<usize> + ReduceIfReachableComparison<V<Word64>, WordRepresentation>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> V<Word32> {
        __invoke_reduce_string_locale_compare_intl_closure::<T, U, V_2, W>(__args)
    }
}

#[cfg(feature = "v8")]
impl algorithm::Invoke<V<Any>, Ptr<OpIndex>> for OpIndex {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(V<Any>) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_op_index_closure_2(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl algorithm::Invoke<OpIndex, Ptr<OpIndex>> for OpIndex {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(OpIndex) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_op_index_closure(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(SwitchOpCase as algorithm::Invoke<SwitchOpCase, Ptr<SwitchOpCase>>: __invoke(__args: impl Fn(SwitchOpCase) -> bool + Copy, __args_2: Self) -> bool = __invoke_switch_op_case_closure);

#[cfg(feature = "v8")]
impl<T: Copy> InvokeAnalyzeClosure<Ptr<ostream>, Ptr<Graph>, OpIndex, bool, Ptr<ostream>, Ptr<Graph>, OpIndex>
    for Ptr<AnalyzeClosure<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<ostream>, __args_3: Ptr<Graph>, __args_4: OpIndex) -> bool {
        __invoke_analyze_closure::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeTestBodyClosure<OpIndex, Type, Ptr<TypeInferenceReducerRefineTypesAfterBranchClosure_2<T>>, OpIndex, 0>
    for Ptr<TypeInferenceReducerRefineTypesAfterBranchClosure_2<T>>
where
    TypeInferenceReducer<T>: GetType,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: OpIndex) -> Type {
        __invoke_refine_types_after_branch_closure_refine_types_after_branch_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> InvokeTryEmitInlineSmiCompareClosure<OpIndex, Ptr<Type>, Ptr<Type>>
    for Ptr<TypeInferenceReducerRefineTypesAfterBranchClosure<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: OpIndex, __args_3: Ptr<Type>) {
        __invoke_refine_types_after_branch_closure_type::<T>(__args, __args_2, __args_3)
    }
}

impl algorithm::Invoke<f64, Ptr<f64>> for f64 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(f64) -> bool + Copy, __args_2: Self) -> bool { __invoke_f64(__args, __args_2) }
}

impl algorithm::Invoke<f32, Ptr<f32>> for f32 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(f32) -> bool + Copy, __args_2: Self) -> bool { __invoke_f32(__args, __args_2) }
}

#[cfg(feature = "v8")]
impl<_Args1: Copy, const N: usize> InvokeFn<_Args1, _Args1, _Args1, Ptr<AddClosure<N>>, _Args1, _Args1, 0>
    for Ptr<AddClosure<N>>
where
    AddClosure<N>: CallWithF32<_Args1>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args1) -> _Args1 {
        __invoke_add_closure::<_Args1, N>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<_Args1: Copy, const N: usize> InvokeFn<_Args1, _Args1, _Args1, Ptr<SubtractClosure<N>>, _Args1, _Args1, 0>
    for Ptr<SubtractClosure<N>>
where
    SubtractClosure<N>: CallWithF32_7<_Args1>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args1) -> _Args1 {
        __invoke_subtract_closure::<_Args1, N>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<_Args1: Copy, const N: usize> InvokeFn<_Args1, _Args1, _Args1, Ptr<MultiplyClosure<N>>, _Args1, _Args1, 0>
    for Ptr<MultiplyClosure<N>>
where
    MultiplyClosure<N>: CallWithF32_5<_Args1>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args1) -> _Args1 {
        __invoke_multiply_closure::<_Args1, N>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<_Args1: Copy, const N: usize> InvokeFn<_Args1, _Args1, _Args1, Ptr<DivideClosure<N>>, _Args1, _Args1, 0>
    for Ptr<DivideClosure<N>>
where
    DivideClosure<N>: CallWithF32_2<_Args1>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args1) -> _Args1 {
        __invoke_divide_closure::<_Args1, N>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<_Args1: Copy, const N: usize> InvokeFn<_Args1, _Args1, _Args1, Ptr<MinClosure<N>>, _Args1, _Args1, 0>
    for Ptr<MinClosure<N>>
where
    MinClosure<N>: CallWithF32_4<_Args1>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args1) -> _Args1 {
        __invoke_min_closure::<_Args1, N>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<_Args1: Copy, const N: usize> InvokeFn<_Args1, _Args1, _Args1, Ptr<MaxClosure<N>>, _Args1, _Args1, 0>
    for Ptr<MaxClosure<N>>
where
    MaxClosure<N>: CallWithF32_3<_Args1>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args1) -> _Args1 {
        __invoke_max_closure::<_Args1, N>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<_Args1: Copy, const N: usize> InvokeFn<_Args1, _Args1, _Args1, Ptr<PowerClosure<N>>, _Args1, _Args1, 0>
    for Ptr<PowerClosure<N>>
where
    PowerClosure<N>: CallWithF32_6<_Args1>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args1) -> _Args1 {
        __invoke_power_closure::<_Args1, N>(__args, __args_2, __args_3)
    }
}

impl algorithm::Invoke<u8, Ptr<u8>> for u8 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(u8) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_closure_4(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<GetPrivateMembersClosure> as InvokeFindOrderedHashTableEntryForSmiKeyClosure<VariableMode, Handle_2<String>, Handle<Object>>: __invoke(__args: Self, __args_2: VariableMode, __args_3: Handle_2<String>, __args_4: Handle<Object>) = __invoke_get_private_members_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<GetPrivateMembersClosure_2> as InvokeFindOrderedHashTableEntryForSmiKeyClosure<VariableMode, Handle_2<String>, Handle<Object>>: __invoke(__args: Self, __args_2: VariableMode, __args_3: Handle_2<String>, __args_4: Handle<Object>) = __invoke_get_private_members_closure_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<DeclaresLocalsClosure> as InvokeAnalyzeClosure<DirectHandle<String>, DirectHandle<Object, Handle<Object>>, ScopeIteratorScopeType, bool, DirectHandle<String>, DirectHandle<Object, Handle<Object>>, ScopeIteratorScopeType>: __invoke(__args: Self, __args_2: DirectHandle<String>, __args_3: DirectHandle<Object, Handle<Object>>, __args_4: ScopeIteratorScopeType) -> bool = __invoke_declares_locals_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<GetVariableInfoClosure> as InvokeAnalyzeClosure<DirectHandle<String>, DirectHandle<Object, Handle<Object>>, ScopeIteratorScopeType, bool, DirectHandle<String>, DirectHandle<Object, Handle<Object>>, ScopeIteratorScopeType>: __invoke(__args: Self, __args_2: DirectHandle<String>, __args_3: DirectHandle<Object, Handle<Object>>, __args_4: ScopeIteratorScopeType) -> bool = __invoke_get_variable_info_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ScopeObjectClosure> as InvokeAnalyzeClosure<DirectHandle<String>, DirectHandle<Object, Handle<Object>>, ScopeIteratorScopeType, bool, DirectHandle<String>, DirectHandle<Object, Handle<Object>>, ScopeIteratorScopeType>: __invoke(__args: Self, __args_2: DirectHandle<String>, __args_3: DirectHandle<Object, Handle<Object>>, __args_4: ScopeIteratorScopeType) -> bool = __invoke_scope_object_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<RemoveAllCoverageInfosClosure> as InvokeHandleReplacementFieldClosure<Handle_2<DebugInfo>, Ptr<RemoveAllCoverageInfosClosure>, Handle_2<DebugInfo>, ()>: __invoke(__args: Self, __args_2: Handle_2<DebugInfo>) = __invoke_remove_all_coverage_infos_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ClearAllDebuggerHintsClosure> as InvokeHandleReplacementFieldClosure<Handle_2<DebugInfo>, Ptr<ClearAllDebuggerHintsClosure>, Handle_2<DebugInfo>, ()>: __invoke(__args: Self, __args_2: Handle_2<DebugInfo>) = __invoke_clear_all_debugger_hints_closure);
#[cfg(feature = "v8")]
rt::forward!(MemoryRange as InvokeTargetFlagEntry<MemoryRange, Ptr<MemoryRange>, Ptr<MemoryRange>>: __invoke(__args: impl Fn(MemoryRange, MemoryRange) -> bool + Copy, __args_2: Self, __args_3: Self) -> bool = crate::src::copies::lib::type_traits::__invoke_memory_range);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CompactMicrotaskQueuesClosure> as InvokeCompactMicrotaskQueuesClosure<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>, Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>>: __invoke(__args: Self, __args_2: Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>) -> bool = __invoke_compact_microtask_queues_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<TryFindNodeClosure> as InvokeOnAddedClosure<Ptr<rt::c_void>, pair<Ptr<rt::c_void>, Ptr<rt::c_void>>, Ptr<Ptr<rt::c_void>>, Ptr<pair<Ptr<rt::c_void>, Ptr<rt::c_void>>>>: __invoke(__args: Self, __args_2: Ptr<rt::c_void>, __args_3: pair<Ptr<rt::c_void>, Ptr<rt::c_void>>) -> bool = __invoke_try_find_node_closure);

#[cfg(feature = "v8")]
impl<T: Copy> InvokeExecuteMainThreadWhileParkedClosure<Ptr<ExecuteBackgroundThreadWhileParkedClosure<T>>>
    for Ptr<ExecuteBackgroundThreadWhileParkedClosure<T>>
where
    LocalHeap: ParkAndExecuteCallbackExecuteJobImplClosure<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) { __invoke_execute_background_thread_while_parked_closure::<T>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy> InvokeExecuteMainThreadWhileParkedClosure<Ptr<ExecuteWhileParkedClosure<T>>>
    for Ptr<ExecuteWhileParkedClosure<T>>
where
    LocalHeap: ParkAndExecuteCallback<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) { __invoke_execute_while_parked_closure::<T>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy> InvokeExecuteMainThreadWhileParkedClosure<Ptr<ExecuteMainThreadWhileParkedClosure<T>>>
    for Ptr<ExecuteMainThreadWhileParkedClosure<T>>
where
    LocalHeap: ParkAndExecuteCallback<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) { __invoke_execute_main_thread_while_parked_closure::<T>(__args) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<SleepInSafepointClosure> as InvokeExecuteMainThreadWhileParkedClosure<Ptr<SleepInSafepointClosure>>: __invoke(__args: Self) = __invoke_sleep_in_safepoint_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ClearFlushedJsFunctionsClosure> as InvokeFindOrderedHashTableEntryForSmiKeyClosure<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>: __invoke(__args: Self, __args_2: TaggedHeapObject, __args_3: CompressedObjectSlot, __args_4: TaggedHeapObject) = __invoke_clear_flushed_js_functions_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ProcessJSWeakRefsClosure> as InvokeFindOrderedHashTableEntryForSmiKeyClosure<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>: __invoke(__args: Self, __args_2: TaggedHeapObject, __args_3: CompressedObjectSlot, __args_4: TaggedHeapObject) = __invoke_process_js_weak_refs_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<LocalClosure> as InvokeLocalClosure<ContextWorklistPair, Ptr<ContextWorklistPair>>: __invoke(__args: Self, __args_2: ContextWorklistPair) = __invoke_local_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ShareWorkClosure> as InvokeAddNegatedPowersClosure<WorklistLocal<TaggedHeapObject, 64>, Ptr<WorklistLocal<TaggedHeapObject, 64>>>: __invoke(__args: Self, __args_2: Ptr<WorklistLocal<TaggedHeapObject, 64>>) = __invoke_share_work_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MarkingWorklistsLocalPopContextClosure> as InvokePopContextClosure: __invoke(__args: Self, __args_2: pair<usize, u32>) -> bool = __invoke_pop_context_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MarkingWorklistsLocalPopContextClosure_2> as InvokePopContextClosure: __invoke(__args: Self, __args_2: pair<usize, u32>) -> bool = __invoke_pop_context_closure_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MarkingWorklistsPrintClosure> as InvokeAddNegatedPowersClosure<ContextWorklistPair, Ptr<ContextWorklistPair>>: __invoke(__args: Self, __args_2: Ptr<ContextWorklistPair>) = crate::src::copies::lib::type_traits::__invoke_print_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MarkingWorklistsIsEmptyClosure> as InvokeAllOfClosure<ContextWorklistPair, Ptr<ContextWorklistPair>>: __invoke(__args: Self, __args_2: ContextWorklistPair) -> bool = __invoke_is_empty_closure_context_worklist_pair);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ReleaseUpToClosure> as InvokeReleaseUpToClosure<PooledPage, Ptr<PooledPage>>: __invoke(__args: Self, __args_2: Ptr<PooledPage>) -> bool = __invoke_release_up_to_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ProcessWeakCellsClosure> as InvokeFindOrderedHashTableEntryForSmiKeyClosure<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject>: __invoke(__args: Self, __args_2: TaggedHeapObject, __args_3: CompressedObjectSlot, __args_4: TaggedHeapObject) = __invoke_process_weak_cells_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<HandleStoreICProtoHandlerClosure> as InvokeHandleReplacementFieldClosure<TNode<Code>, Ptr<HandleStoreICProtoHandlerClosure>, TNode<Code>, ()>: __invoke(__args: Self, __args_2: TNode<Code>) = __invoke_handle_store_ic_proto_handler_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<HandleStoreFieldAndReturnClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<JSObject>: __invoke(__args: Self) -> TNode<JSObject> = __invoke_handle_store_field_and_return_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<StoreICFrequentHandlerClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<JSObject>: __invoke(__args: Self) -> TNode<JSObject> = __invoke_store_ic_frequent_handler_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<LoadICFieldClosure> as InvokeRunPromiseHookClosure: __invoke(__args: Self) -> CodeAssemblerCheckedNode<Object, true> = __invoke_load_ic_field_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<HandleLoadFieldClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<JSObject>: __invoke(__args: Self) -> TNode<JSObject> = __invoke_handle_load_field_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateCloneObjectICSlowClosure> as InvokeTryEmitInlineSmiCompareClosure<TNode<Name>, Ptr<function_3<TNode<Object>>>, function_3<TNode<Object>>>: __invoke(__args: Self, __args_2: TNode<Name>, __args_3: Ptr<function_3<TNode<Object>>>) = __invoke_generate_clone_object_ic_slow_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<AccessorAssemblerLazyLoadICParametersClosure> as InvokeHashNodeClosure<TNode<TaggedIndex>, Ptr<AccessorAssemblerLazyLoadICParametersClosure>, 0, (), ()>: __invoke(__args: Self) -> TNode<TaggedIndex> = __invoke_lazy_load_ic_parameters_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<AccessorAssemblerLazyLoadICParametersClosure_2> as InvokeHashNodeClosure<TNode<Context>, Ptr<AccessorAssemblerLazyLoadICParametersClosure_2>, 0, (), ()>: __invoke(__args: Self) -> TNode<Context> = __invoke_lazy_load_ic_parameters_closure_2);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<AccessorAssemblerLazyLoadICParametersClosure_3> as InvokeHashNodeClosure<TNode<Object>, Ptr<AccessorAssemblerLazyLoadICParametersClosure_3>, 0, (), ()>: __invoke(__args: Self) -> TNode<Object> = __invoke_lazy_load_ic_parameters_closure_3);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<ExitPointClosure> as InvokeHandleReplacementFieldClosure<TNode<Object>, Ptr<ExitPointClosure>, TNode<Object>, ()>: __invoke(__args: Self, __args_2: TNode<Object>) = __invoke_exit_point_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure> as InvokeGenerateSubtractWithFeedbackClosure<Number>: __invoke(__args: Self, __args_2: TNode<Smi>, __args_3: TNode<Smi>, __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>) -> TNode<Number> = __invoke_generate_subtract_with_feedback_closure_smi);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2> as InvokeFn<TNode<Float64T>, TNode<Float64T>, TNode<Float64T>, Ptr<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure_2>, TNode<Float64T>, TNode<Float64T>, 0>: __invoke(__args: Self, __args_2: TNode<Float64T>, __args_3: TNode<Float64T>) -> TNode<Float64T> = __invoke_generate_subtract_with_feedback_closure_float64_t);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure> as InvokeGenerateSubtractWithFeedbackClosure<Number>: __invoke(__args: Self, __args_2: TNode<Smi>, __args_3: TNode<Smi>, __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>) -> TNode<Number> = __invoke_generate_multiply_with_feedback_closure_smi);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2> as InvokeFn<TNode<Float64T>, TNode<Float64T>, TNode<Float64T>, Ptr<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure_2>, TNode<Float64T>, TNode<Float64T>, 0>: __invoke(__args: Self, __args_2: TNode<Float64T>, __args_3: TNode<Float64T>) -> TNode<Float64T> = __invoke_generate_multiply_with_feedback_closure_float64_t);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<BinaryOpAssemblerGenerateDivideWithFeedbackClosure> as InvokeAnalyzeClosure<TNode<Smi>, TNode<Smi>, Ptr<TypedCodeAssemblerVariable<Smi>>, TNode<Object>, TNode<Smi>, TNode<Smi>, Ptr<TypedCodeAssemblerVariable<Smi>>>: __invoke(__args: Self, __args_2: TNode<Smi>, __args_3: TNode<Smi>, __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>) -> TNode<Object> = __invoke_generate_divide_with_feedback_closure_smi);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2> as InvokeFn<TNode<Float64T>, TNode<Float64T>, TNode<Float64T>, Ptr<BinaryOpAssemblerGenerateDivideWithFeedbackClosure_2>, TNode<Float64T>, TNode<Float64T>, 0>: __invoke(__args: Self, __args_2: TNode<Float64T>, __args_3: TNode<Float64T>) -> TNode<Float64T> = __invoke_generate_divide_with_feedback_closure_float64_t);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<BinaryOpAssemblerGenerateModulusWithFeedbackClosure> as InvokeGenerateSubtractWithFeedbackClosure<Number>: __invoke(__args: Self, __args_2: TNode<Smi>, __args_3: TNode<Smi>, __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>) -> TNode<Number> = __invoke_generate_modulus_with_feedback_closure_smi);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2> as InvokeFn<TNode<Float64T>, TNode<Float64T>, TNode<Float64T>, Ptr<BinaryOpAssemblerGenerateModulusWithFeedbackClosure_2>, TNode<Float64T>, TNode<Float64T>, 0>: __invoke(__args: Self, __args_2: TNode<Float64T>, __args_3: TNode<Float64T>) -> TNode<Float64T> = __invoke_generate_modulus_with_feedback_closure_float64_t);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure> as InvokeGenerateSubtractWithFeedbackClosure<HeapNumber>: __invoke(__args: Self, __args_2: TNode<Smi>, __args_3: TNode<Smi>, __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>) -> TNode<HeapNumber> = __invoke_generate_exponentiate_with_feedback_closure_smi);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2> as InvokeFn<TNode<Float64T>, TNode<Float64T>, TNode<Float64T>, Ptr<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure_2>, TNode<Float64T>, TNode<Float64T>, 0>: __invoke(__args: Self, __args_2: TNode<Float64T>, __args_3: TNode<Float64T>) -> TNode<Float64T> = __invoke_generate_exponentiate_with_feedback_closure_float64_t);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<MakeVectorSlotFeedbackUpdaterClosure> as InvokeHandleReplacementFieldClosure<TNode<Smi>, Ptr<MakeVectorSlotFeedbackUpdaterClosure>, TNode<Smi>, ()>: __invoke(__args: Self, __args_2: TNode<Smi>) = __invoke_make_vector_slot_feedback_updater_closure);

#[cfg(feature = "builtins")]
impl<const N: u8, const M: i32>
    InvokeTestBodyClosure<
        TNode<Float64T>,
        TNode<Float64T>,
        Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<N>>,
        TNode<Float64T>,
        M,
    > for Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure_2<N>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: TNode<Float64T>) -> TNode<Float64T> {
        __invoke_increment_or_decrement_closure_float64_t::<N, M>(__args, __args_2)
    }
}

#[cfg(feature = "builtins")]
impl<const N: u8, const M: i32>
    InvokeFn<
        TNode<Context>,
        TNode<HeapObject>,
        TNode<HeapObject>,
        Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<N>>,
        TNode<Context>,
        TNode<HeapObject>,
        M,
    > for Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure_3<N>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: TNode<Context>, __args_3: TNode<HeapObject>) -> TNode<HeapObject> {
        __invoke_increment_or_decrement_closure_context::<N, M>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(Ptr<CallJSWithSpreadAndDispatchClosure> as InvokeRunPromiseHookClosure: __invoke(__args: Self) -> CodeAssemblerCheckedNode<Object, true> = __invoke_call_js_with_spread_and_dispatch_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<BinaryOpWithFeedbackWithoutDispatchClosure> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<Union<FeedbackVector, Undefined>>: __invoke(__args: Self) -> TNode<Union<FeedbackVector, Undefined>> = __invoke_binary_op_with_feedback_without_dispatch_closure);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<GenerateImplClosure> as InvokeRunPromiseHookClosure: __invoke(__args: Self) -> CodeAssemblerCheckedNode<Object, true> = __invoke_generate_impl_closure);

impl algorithm::Invoke<u16, Ptr<u16>> for u16 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(u16) -> bool + Copy, __args_2: Self) -> bool { __invoke_u16(__args, __args_2) }
}

#[cfg(feature = "v8")]
impl<U: Copy, T: Copy, const N: i32> InvokeForEachOperandClosure<U, Ptr<U>, N>
    for Ptr<PushArgumentsForBuiltinClosure<T, U>>
where
    PushAllHelper<U>: PushWithMasm<U> + PushReverse<U>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: U) {
        __invoke_push_arguments_for_builtin_closure::<T, U, N>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<_Args1: Copy, T: Copy, const N: u16> crate::lib::tuple::Invoke<_Args1, usize, N> for Ptr<HashNodeClosure<T>>
where
    usize: FastHashCombine<_Args1, Ptr<_Args1>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<_Args1>) -> usize {
        __invoke_hash_node_closure_hash_node_closure::<_Args1, T, N>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<_Args1: Copy, _Args2: Copy, T: Copy, const N: u16> InvokeI32<_Args1, _Args2, usize, _Args1, _Args2, N, ()>
    for Ptr<HashNodeClosure<T>>
where
    usize: FastHashCombineFloat64<_Args1, _Args2, Ptr<_Args1>, Ptr<_Args2>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<_Args1>, __args_3: Ptr<_Args2>) -> usize {
        __invoke_hash_node_closure_2::<_Args1, _Args2, T, N>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<HashNodeClosure<CheckInstanceType>> as InvokeCheckType<usize>: __invoke(__args: Self, __args_2: Ptr<CheckType>, __args_3: Ptr<InstanceType>, __args_4: Ptr<InstanceType>) -> usize = crate::src::copies::lib::type_traits::__invoke_hash_node_closure);

#[cfg(feature = "v8")]
impl<T: Copy, const N: u16> InvokeHashNodeClosure<usize, HashNodeClosure<T>, N, (), ()> for Ptr<HashNodeClosure<T>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> usize { __invoke_hash_node_closure::<T, N>(__args) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<AllOfInstanceTypesUnsafeClosure> as InvokeAllOfClosure<MapRef, MapRef>: __invoke(__args: Self, __args_2: MapRef) -> bool = __invoke_all_of_instance_types_unsafe_closure_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<StackArgsClosure> as InvokeHashEqHash<i32, Input, Ptr<StackArgsClosure>, i32, (), (), (), (), (), (), (), (), (), (), (), ()>: __invoke(__args: Self, __args_2: i32) -> Input = __invoke_stack_args_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CallWithSpreadArgsNoSpreadClosure> as InvokeHashEqHash<i32, Input, Ptr<CallWithSpreadArgsNoSpreadClosure>, i32, (), (), (), (), (), (), (), (), (), (), (), ()>: __invoke(__args: Self, __args_2: i32) -> Input = __invoke_args_no_spread_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<ConstructWithSpreadArgsNoSpreadClosure> as InvokeHashEqHash<i32, Input, Ptr<ConstructWithSpreadArgsNoSpreadClosure>, i32, (), (), (), (), (), (), (), (), (), (), (), ()>: __invoke(__args: Self, __args_2: i32) -> Input = __invoke_args_no_spread_closure_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NodeBaseInputsClosure> as InvokeHashEqHash<i32, Input, Ptr<NodeBaseInputsClosure>, i32, (), (), (), (), (), (), (), (), (), (), (), ()>: __invoke(__args: Self, __args_2: i32) -> Input = __invoke_inputs_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NodeBaseInputsClosure_2> as InvokeHashEqHash<i32, ConstInput, Ptr<NodeBaseInputsClosure_2>, i32, (), (), (), (), (), (), (), (), (), (), (), ()>: __invoke(__args: Self, __args_2: i32) -> ConstInput = __invoke_inputs_closure_2);

#[cfg(feature = "v8")]
impl<const N: usize, T: Copy>
    InvokeHashEqHash<i32, Input, Ptr<ArgsFromToClosure<N, T>>, i32, (), (), (), (), (), (), (), (), (), (), (), ()>
    for Ptr<ArgsFromToClosure<N, T>>
where
    VarargsNodeTMixin<N, NodeTMixin<ValueNode, T>, T>: Arg,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32) -> Input { __invoke_args_from_to_closure::<N, T>(__args, __args_2) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<KnownNodeAspectsClearUnstableNodeAspectsForElementsTransitionClosure> as InvokeFindGenericClosure<MapRef, MapRef>: __invoke(__args: Self, __args_2: MapRef) -> bool = __invoke_clear_unstable_node_aspects_for_elements_transition_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<RewireLoopConnectionsClosure> as InvokeHashEqHash<Ptr<ExitEdge>, i32, Ptr<RewireLoopConnectionsClosure>, Ptr<ExitEdge>, (), (), (), (), (), (), (), (), (), (), (), ()>: __invoke(__args: Self, __args_2: Ptr<ExitEdge>) -> i32 = __invoke_rewire_loop_connections_closure);

#[cfg(feature = "v8")]
impl<_Args1: Copy, T: Copy, U: Copy> crate::lib::tuple::Invoke<_Args1, Ptr<T>, 0> for Ptr<TryCSEClosure<T, U>>
where
    KnownNodeAspects: FindExpressionWithArgs<U, _Args1, T, Ptr<_Args1>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<_Args1>) -> Ptr<T> {
        __invoke_try_cse_closure_try_cse_closure::<_Args1, T, U>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<_Args1: Copy, _Args2: Copy, T: Copy, const N: usize> InvokeI32<_Args1, _Args2, Ptr<T>, _Args1, _Args2, 0, ()>
    for Ptr<TryCSEClosure<T, array<Ptr<ValueNode>, N>>>
where
    KnownNodeAspects: FindExpressionWith2Args<N, _Args1, _Args2, T, Ptr<_Args1>, Ptr<_Args2>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<_Args1>, __args_3: Ptr<_Args2>) -> Ptr<T> {
        __invoke_try_cse_closure_2::<_Args1, _Args2, T, N>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<TryCSEClosure<CheckInstanceType>> as InvokeCheckType<Ptr<CheckInstanceType>>: __invoke(__args: Self, __args_2: Ptr<CheckType>, __args_3: Ptr<InstanceType>, __args_4: Ptr<InstanceType>) -> Ptr<CheckInstanceType> = __invoke_try_cse_closure_check_type);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const N: u16> InvokeHashNodeClosure<Ptr<T>, TryCSEClosure<T, U>, N, (), ()>
    for Ptr<TryCSEClosure<T, U>>
where
    KnownNodeAspects: FindExpression<U, T, N>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> Ptr<T> { __invoke_try_cse_closure::<T, U, N>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy> InvokeFlushNodesToBlockClosure<pair<i32, Ptr<Node>>, Ptr<pair<i32, Ptr<Node>>>>
    for Ptr<FlushNodesToBlockClosure<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: pair<i32, Ptr<Node>>, __args_3: pair<i32, Ptr<Node>>) -> bool {
        __invoke_flush_nodes_to_block_closure::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(SpillSlotInfo as InvokeU32<u32, u32, Ptr<SpillSlotInfo>, Ptr<u32>>: __invoke(__args: impl Fn(SpillSlotInfo, u32) -> bool + Copy, __args_2: Self, __args_3: u32) -> bool = __invoke_spill_slot_info);
#[cfg(feature = "v8")]
rt::forward!(u32 as InvokeTargetFlagEntry<SpillSlotInfo, Ptr<u32>, Ptr<SpillSlotInfo>>: __invoke(__args: impl Fn(u32, SpillSlotInfo) -> bool + Copy, __args_2: Self, __args_3: SpillSlotInfo) -> bool = __invoke_u32_spill_slot_info);
#[cfg(feature = "v8")]
rt::forward!(Ptr<PopulateResolvedOptionsClosure> as InvokeLocalClosure<Ptr<i8>, Ptr<Ptr<i8>>>: __invoke(__args: Self, __args_2: Ptr<i8>) = __invoke_populate_resolved_options_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MapUpdaterCompleteInobjectSlackTrackingClosure> as InvokeHandleReplacementFieldClosure<Tagged<Map>, Ptr<MapUpdaterCompleteInobjectSlackTrackingClosure>, Tagged<Map>, ()>: __invoke(__args: Self, __args_2: Tagged<Map>) = __invoke_complete_inobject_slack_tracking_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MapUpdaterCompleteInobjectSlackTrackingClosure_2> as InvokeHandleReplacementFieldClosure<Tagged<Map>, Ptr<MapUpdaterCompleteInobjectSlackTrackingClosure_2>, Tagged<Map>, ()>: __invoke(__args: Self, __args_2: Tagged<Map>) = __invoke_complete_inobject_slack_tracking_closure_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<NewInstanceClosure> as InvokeNewInstanceClosure<MaybeLocal<Value>, Ptr<MaybeLocal<Value>>>: __invoke(__args: Self, __args_2: MaybeLocal<Value>) -> bool = __invoke_new_instance_closure);
#[cfg(feature = "v8")]
rt::forward!(unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>> as algorithm::Invoke<unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>, Ptr<unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>>>: __invoke(__args: impl Fn(unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>) -> bool + Copy, __args_2: Self) -> bool = __invoke_heap_snapshot);
#[cfg(feature = "v8")]
rt::forward!(Ptr<CollectTemporaryNativeContextTagsClosure> as InvokeHandleReplacementFieldClosure<Handle_2<NativeContext>, Ptr<CollectTemporaryNativeContextTagsClosure>, Handle_2<NativeContext>, ()>: __invoke(__args: Self, __args_2: Handle_2<NativeContext>) = __invoke_collect_temporary_native_context_tags_closure);

#[cfg(feature = "v8")]
impl
    algorithm::Invoke<
        unique_ptr<CpuProfile, default_delete<CpuProfile>>,
        Ptr<unique_ptr<CpuProfile, default_delete<CpuProfile>>>,
    > for unique_ptr<CpuProfile, default_delete<CpuProfile>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: impl Fn(unique_ptr<CpuProfile, default_delete<CpuProfile>>) -> bool + Copy,
        __args_2: Self,
    ) -> bool {
        __invoke_cpu_profile(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<U: Copy, T: Copy, const N: i32, const M: i32, const K: i32, const L: i32, const N2: u8, const N2_2: u8>
    InvokeForEachOperandClosureWithArgs<
        integral_constant<U>,
        integral_constant<U>,
        ForEachOperandClosure<T>,
        Ptr<integral_constant<U>>,
        Ptr<integral_constant<U>>,
        N,
        M,
        K,
        L,
        N2,
        N2_2,
    > for Ptr<ForEachOperandClosure<T>>
where
    ForEachOperandClosure<T>: CallWith2Ops<U, integral_constant<U>, N, M, K, L, N2, N2_2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: integral_constant<U>, __args_3: integral_constant<U>) {
        __invoke_for_each_operand_closure_bytecode_operand_names_operand::<T, U, N, M, K, L, N2, N2_2>(
            __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl<U: Copy, T: Copy, const N: i32> InvokeForEachOperandClosure<integral_constant<U>, Ptr<integral_constant<U>>, N>
    for Ptr<ForEachOperandClosure<T>>
where
    ForEachOperandClosure<T>: CallWithOps<U, integral_constant<U>, N>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: integral_constant<U>) {
        __invoke_for_each_operand_closure::<T, U, N>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<
    U: Copy,
    T: Copy,
    const N: u8,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
>
    InvokeForEachOperandClosureWith5Args<
        integral_constant<U>,
        integral_constant<U>,
        integral_constant<U>,
        integral_constant<U>,
        integral_constant<U>,
        integral_constant<U>,
        ForEachOperandClosure<T>,
        Ptr<integral_constant<U>>,
        Ptr<integral_constant<U>>,
        Ptr<integral_constant<U>>,
        Ptr<integral_constant<U>>,
        Ptr<integral_constant<U>>,
        Ptr<integral_constant<U>>,
        N,
        M,
        K,
        L,
        N2,
        N2_2,
        N2_3,
        N2_4,
        N2_5,
    > for Ptr<ForEachOperandClosure<T>>
where
    ForEachOperandClosure<T>: CallWith6Ops<U, integral_constant<U>, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>,
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<U>,
        __args_3: integral_constant<U>,
        __args_4: integral_constant<U>,
        __args_5: integral_constant<U>,
        __args_6: integral_constant<U>,
        __args_7: integral_constant<U>,
    ) {
        __invoke_for_each_operand_closure_bytecode_operand_names_operand_for_each_operand_closure::<
            T,
            U,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
            N2_3,
            N2_4,
            N2_5,
        >(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
    }
}

#[cfg(feature = "v8")]
impl<
    U: Copy,
    T: Copy,
    const N: u8,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
>
    InvokeForEachOperandClosureWith6Args<
        integral_constant<U>,
        integral_constant<U>,
        integral_constant<U>,
        integral_constant<U>,
        integral_constant<U>,
        integral_constant<U>,
        integral_constant<U>,
        ForEachOperandClosure<T>,
        Ptr<integral_constant<U>>,
        Ptr<integral_constant<U>>,
        Ptr<integral_constant<U>>,
        Ptr<integral_constant<U>>,
        Ptr<integral_constant<U>>,
        Ptr<integral_constant<U>>,
        Ptr<integral_constant<U>>,
        N,
        M,
        K,
        L,
        N2,
        N2_2,
        N2_3,
        N2_4,
    > for Ptr<ForEachOperandClosure<T>>
where
    ForEachOperandClosure<T>: CallWith7Ops<U, integral_constant<U>, N, M, K, L, N2, N2_2, N2_3, N2_4>,
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<U>,
        __args_3: integral_constant<U>,
        __args_4: integral_constant<U>,
        __args_5: integral_constant<U>,
        __args_6: integral_constant<U>,
        __args_7: integral_constant<U>,
        __args_8: integral_constant<U>,
    ) {
        __invoke_for_each_operand_closure_bytecode_operand_names_operand_bytecode_operand_names_operand::<
            T,
            U,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
            N2_3,
            N2_4,
        >(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
    }
}

#[cfg(feature = "v8")]
impl<
    U: Copy,
    V: Copy,
    T: Copy,
    W: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
>
    InvokeGetArgumentValuesAsTupleClosure<
        integral_constant<U>,
        integral_constant<U>,
        V,
        GetArgumentValuesAsTupleClosure<T>,
        Ptr<integral_constant<U>>,
        Ptr<integral_constant<U>>,
        W,
        N,
        M,
        K,
        L,
        N2,
        N2_2,
    > for Ptr<GetArgumentValuesAsTupleClosure<T>>
where
    V: iterator::New<W, Ptr<Label>, W, Ptr<Label>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: integral_constant<U>, __args_3: integral_constant<U>) -> V {
        __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand_get_argument_values_as_tuple_closure::<T, U, V, W, N, M, K, L, N2, N2_2>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<U: Copy, V: Copy, T: Copy, const N: u8, const M: u8, const K: i32>
    InvokeResolveAllClosure<
        integral_constant<U>,
        V,
        GetArgumentValuesAsTupleClosure<T>,
        Ptr<integral_constant<U>>,
        (),
        N,
        M,
        K,
    > for Ptr<GetArgumentValuesAsTupleClosure<T>>
where
    GetArgumentValuesAsTupleClosure<T>: CallWithOps_2<U, V, integral_constant<U>, N, M, K>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: integral_constant<U>) -> V {
        __invoke_get_argument_values_as_tuple_closure::<T, U, V, N, M, K>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckSpecialClassRanges,
        TupleStandardCharacterSetU32,
        integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
    > for Ptr<RawMatchClosure_36<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
    ) -> TupleStandardCharacterSetU32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith5Args<
        BytecodeOperandNamesOperandSkipUntilChar,
        u16,
        integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    > for Ptr<RawMatchClosure_52<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    ) -> TupleI16I32U16 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_move::<T>(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith6Args<
        BytecodeOperandNamesOperandSkipUntilCharAnd,
        u32,
        integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
    > for Ptr<RawMatchClosure_53<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        __args_8: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
    ) -> TupleI16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_move_2::<T>(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith5Args<
        BytecodeOperandNamesOperandSkipUntilBitInTable,
        Ptr<u8>,
        integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    > for Ptr<RawMatchClosure_54<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    ) -> TupleI16I32Str {
        __invoke_raw_match_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_move_3::<T>(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith6Args<
        BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
        Ptr<u8>,
        integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    > for Ptr<RawMatchClosure_55<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        __args_8: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    ) -> TupleI16Str {
        __invoke_raw_match_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_move_4::<T>(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith6Args<
        BytecodeOperandNamesOperandSkipUntilCharOrChar,
        u16,
        integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
    > for Ptr<RawMatchClosure_56<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        __args_3: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        __args_4: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        __args_5: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        __args_6: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        __args_7: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        __args_8: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
    ) -> TupleI16U16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_move_5::<T>(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosure<
        BytecodeOperandNamesOperandPushBacktrack,
        tuple_1_4,
        integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
    > for Ptr<RawMatchClosure_39<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
    ) -> tuple_1_4 {
        __invoke_raw_match_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandPushRegister,
        TupleU16StackCheckFlag,
        integral_constant<BytecodeOperandNamesOperandPushRegister>,
    > for Ptr<RawMatchClosure<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandPushRegister>,
        __args_3: integral_constant<BytecodeOperandNamesOperandPushRegister>,
    ) -> TupleU16StackCheckFlag {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_2::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandSetRegister,
        TupleU16I32,
        integral_constant<BytecodeOperandNamesOperandSetRegister>,
    > for Ptr<RawMatchClosure_2<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandSetRegister>,
        __args_3: integral_constant<BytecodeOperandNamesOperandSetRegister>,
    ) -> TupleU16I32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_3::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandClearRegisters,
        TupleU16U16,
        integral_constant<BytecodeOperandNamesOperandClearRegisters>,
    > for Ptr<RawMatchClosure_3<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandClearRegisters>,
        __args_3: integral_constant<BytecodeOperandNamesOperandClearRegisters>,
    ) -> TupleU16U16 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_4::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandAdvanceRegister,
        TupleU16I16,
        integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
    > for Ptr<RawMatchClosure_4<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
        __args_3: integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
    ) -> TupleU16I16 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_5::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandWriteCurrentPositionToRegister,
        TupleU16I16,
        integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
    > for Ptr<RawMatchClosure_5<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
        __args_3: integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
    ) -> TupleU16I16 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_6::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosure<
        BytecodeOperandNamesOperandReadCurrentPositionFromRegister,
        TupleU16,
        integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
    > for Ptr<RawMatchClosure_40<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
    ) -> TupleU16 {
        __invoke_raw_match_closure_2::<T>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosure<
        BytecodeOperandNamesOperandWriteStackPointerToRegister,
        TupleU16,
        integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
    > for Ptr<RawMatchClosure_41<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
    ) -> TupleU16 {
        __invoke_raw_match_closure_3::<T>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosure<
        BytecodeOperandNamesOperandReadStackPointerFromRegister,
        TupleU16,
        integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
    > for Ptr<RawMatchClosure_42<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
    ) -> TupleU16 {
        __invoke_raw_match_closure_4::<T>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosure<
        BytecodeOperandNamesOperandBacktrack,
        TupleI16,
        integral_constant<BytecodeOperandNamesOperandBacktrack>,
    > for Ptr<RawMatchClosure_43<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: integral_constant<BytecodeOperandNamesOperandBacktrack>) -> TupleI16 {
        __invoke_raw_match_closure_5::<T>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosure<
        BytecodeOperandNamesOperandPopRegister,
        TupleU16,
        integral_constant<BytecodeOperandNamesOperandPopRegister>,
    > for Ptr<RawMatchClosure_44<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: integral_constant<BytecodeOperandNamesOperandPopRegister>) -> TupleU16 {
        __invoke_raw_match_closure_6::<T>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosure<
        BytecodeOperandNamesOperandAdvanceCurrentPosition,
        TupleI16,
        integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
    > for Ptr<RawMatchClosure_45<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
    ) -> TupleI16 {
        __invoke_raw_match_closure_7::<T>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosure<
        BytecodeOperandNamesOperandGoTo,
        tuple_1_4,
        integral_constant<BytecodeOperandNamesOperandGoTo>,
    > for Ptr<RawMatchClosure_46<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: integral_constant<BytecodeOperandNamesOperandGoTo>) -> tuple_1_4 {
        __invoke_raw_match_closure_8::<T>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandAdvanceCpAndGoto,
        crate::src::copies::lib::tuple::TupleI16U32,
        integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
    > for Ptr<RawMatchClosure_6<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
        __args_3: integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
    ) -> crate::src::copies::lib::tuple::TupleI16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_7::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosure<
        BytecodeOperandNamesOperandCheckFixedLengthLoop,
        tuple_1_4,
        integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
    > for Ptr<RawMatchClosure_47<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
    ) -> tuple_1_4 {
        __invoke_raw_match_closure_9::<T>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith2Args<
        BytecodeOperandNamesOperandLoadCurrentCharacter,
        i16,
        i32,
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
    > for Ptr<RawMatchClosure_7<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        __args_3: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        __args_4: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
    ) -> tuple<i16, i32, u32> {
        __invoke_raw_match_closure_raw_match_closure::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosure<
        BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked,
        TupleI16,
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
    > for Ptr<RawMatchClosure_48<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
    ) -> TupleI16 {
        __invoke_raw_match_closure_10::<T>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith2Args<
        BytecodeOperandNamesOperandLoad2CurrentChars,
        i16,
        i32,
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
    > for Ptr<RawMatchClosure_8<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        __args_3: integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        __args_4: integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
    ) -> tuple<i16, i32, u32> {
        __invoke_raw_match_closure_raw_match_closure_2::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosure<
        BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked,
        TupleI16,
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
    > for Ptr<RawMatchClosure_49<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
    ) -> TupleI16 {
        __invoke_raw_match_closure_11::<T>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith2Args<
        BytecodeOperandNamesOperandLoad4CurrentChars,
        i16,
        i32,
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
    > for Ptr<RawMatchClosure_9<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        __args_3: integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        __args_4: integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
    ) -> tuple<i16, i32, u32> {
        __invoke_raw_match_closure_raw_match_closure_3::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosure<
        BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked,
        TupleI16,
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
    > for Ptr<RawMatchClosure_50<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
    ) -> TupleI16 {
        __invoke_raw_match_closure_12::<T>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheck4Chars,
        TupleU32U32,
        integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
    > for Ptr<RawMatchClosure_10<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
    ) -> TupleU32U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_8::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckCharacter,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
    > for Ptr<RawMatchClosure_11<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
    ) -> TupleU16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_9::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckNot4Chars,
        TupleU32U32,
        integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
    > for Ptr<RawMatchClosure_12<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
    ) -> TupleU32U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_10::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckNotCharacter,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
    > for Ptr<RawMatchClosure_13<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
    ) -> TupleU16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_11::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith2Args<
        BytecodeOperandNamesOperandAndCheck4Chars,
        u32,
        u32,
        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
    > for Ptr<RawMatchClosure_14<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        __args_3: integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        __args_4: integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
    ) -> tuple<u32, u32, u32> {
        __invoke_raw_match_closure_raw_match_closure_4::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith2Args<
        BytecodeOperandNamesOperandCheckCharacterAfterAnd,
        u16,
        u32,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
    > for Ptr<RawMatchClosure_15<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        __args_4: integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
    ) -> tuple<u16, u32, u32> {
        __invoke_raw_match_closure_raw_match_closure_5::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith2Args<
        BytecodeOperandNamesOperandAndCheckNot4Chars,
        u32,
        u32,
        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
    > for Ptr<RawMatchClosure_16<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        __args_3: integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        __args_4: integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
    ) -> tuple<u32, u32, u32> {
        __invoke_raw_match_closure_raw_match_closure_6::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith2Args<
        BytecodeOperandNamesOperandCheckNotCharacterAfterAnd,
        u16,
        u32,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
    > for Ptr<RawMatchClosure_17<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        __args_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
    ) -> tuple<u16, u32, u32> {
        __invoke_raw_match_closure_raw_match_closure_7::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith2Args<
        BytecodeOperandNamesOperandCheckCharacterInRange,
        u16,
        u16,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
    > for Ptr<RawMatchClosure_19<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        __args_4: integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
    ) -> tuple<u16, u16, u32> {
        __invoke_raw_match_closure_raw_match_closure_8::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith2Args<
        BytecodeOperandNamesOperandCheckCharacterNotInRange,
        u16,
        u16,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
    > for Ptr<RawMatchClosure_20<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        __args_4: integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
    ) -> tuple<u16, u16, u32> {
        __invoke_raw_match_closure_raw_match_closure_9::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckBitInTable,
        TupleU32<Ptr<u8>>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
    > for Ptr<RawMatchClosure_21<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
    ) -> TupleU32<Ptr<u8>> {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_12::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckCharacterLT,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
    > for Ptr<RawMatchClosure_22<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
    ) -> TupleU16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_13::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckCharacterGT,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
    > for Ptr<RawMatchClosure_23<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
    ) -> TupleU16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_14::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith2Args<
        BytecodeOperandNamesOperandIfRegisterLT,
        u16,
        i32,
        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
    > for Ptr<RawMatchClosure_24<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        __args_3: integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        __args_4: integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
    ) -> tuple<u16, i32, u32> {
        __invoke_raw_match_closure_raw_match_closure_10::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWith2Args<
        BytecodeOperandNamesOperandIfRegisterGE,
        u16,
        i32,
        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
    > for Ptr<RawMatchClosure_25<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        __args_3: integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        __args_4: integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
    ) -> tuple<u16, i32, u32> {
        __invoke_raw_match_closure_raw_match_closure_11::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandIfRegisterEqPos,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
    > for Ptr<RawMatchClosure_26<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
        __args_3: integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
    ) -> TupleU16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_15::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckNotBackRef,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
    > for Ptr<RawMatchClosure_27<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
    ) -> TupleU16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_16::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckNotBackRefBackward,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
    > for Ptr<RawMatchClosure_28<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
    ) -> TupleU16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_17::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
    > for Ptr<RawMatchClosure_29<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
    ) -> TupleU16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_18::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckNotBackRefNoCase,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
    > for Ptr<RawMatchClosure_30<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
    ) -> TupleU16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_19::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
    > for Ptr<RawMatchClosure_31<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
    ) -> TupleU16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_20::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
    > for Ptr<RawMatchClosure_32<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
    ) -> TupleU16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_21::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckAtStart,
        crate::src::copies::lib::tuple::TupleI16U32,
        integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
    > for Ptr<RawMatchClosure_33<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
    ) -> crate::src::copies::lib::tuple::TupleI16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_22::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckNotAtStart,
        crate::src::copies::lib::tuple::TupleI16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
    > for Ptr<RawMatchClosure_34<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
    ) -> crate::src::copies::lib::tuple::TupleI16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_23::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosure<
        BytecodeOperandNamesOperandSetCurrentPositionFromEnd,
        TupleI16,
        integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
    > for Ptr<RawMatchClosure_51<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
    ) -> TupleI16 {
        __invoke_raw_match_closure_13::<T>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeRawMatchClosureWithArgs<
        BytecodeOperandNamesOperandCheckPosition,
        crate::src::copies::lib::tuple::TupleI16U32,
        integral_constant<BytecodeOperandNamesOperandCheckPosition>,
    > for Ptr<RawMatchClosure_35<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandCheckPosition>,
        __args_3: integral_constant<BytecodeOperandNamesOperandCheckPosition>,
    ) -> crate::src::copies::lib::tuple::TupleI16U32 {
        __invoke_raw_match_closure_bytecode_operand_names_operand_move_24::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(u32 as InvokeTargetFlagEntry<BuiltinLookupEntry, Ptr<u32>, Ptr<BuiltinLookupEntry>>: __invoke(__args: impl Fn(u32, BuiltinLookupEntry) -> bool + Copy, __args_2: Self, __args_3: BuiltinLookupEntry) -> bool = __invoke_u32_builtin_lookup_entry);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<OptimizeCfgClosure> as InvokeOptimizeCfgClosure<cfg::Block, Ptr<Ptr<cfg::Block>>>: __invoke(__args: Self, __args_2: Ptr<cfg::Block>) -> bool = __invoke_optimize_cfg_closure);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<GenerateMacroFunctionDeclarationClosure> as InvokeFindOrderedHashTableEntryForSmiKeyClosure<Ptr<ostream>, usize, usize>: __invoke(__args: Self, __args_2: Ptr<ostream>, __args_3: usize, __args_4: usize) = __invoke_generate_macro_function_declaration_closure);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<LookupCallableClosureMethod> as InvokeLookupCallableClosure: __invoke(__args: Self, __args_2: usize, __args_3: usize) -> bool = __invoke_lookup_callable_closure);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<LookupCallableClosureDeclarable> as InvokeLookupCallableClosure: __invoke(__args: Self, __args_2: usize, __args_3: usize) -> bool = __invoke_lookup_callable_closure_2);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<WriteFieldOffsetGetterClosure> as InvokeHandleReplacementFieldClosure<Ptr<ostream>, Ptr<WriteFieldOffsetGetterClosure>, Ptr<ostream>, ()>: __invoke(__args: Self, __args_2: Ptr<ostream>) = __invoke_write_field_offset_getter_closure);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<ImplementationVisitorGenerateExportedMacrosAssemblerClosure> as InvokeFindOrderedHashTableEntryForSmiKeyClosure<Ptr<ostream>, usize, usize>: __invoke(__args: Self, __args_2: Ptr<ostream>, __args_3: usize, __args_4: usize) = __invoke_generate_exported_macros_assembler_closure_usize);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2> as InvokeHandleReplacementFieldClosure<Ptr<ostream>, Ptr<ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2>, Ptr<ostream>, ()>: __invoke(__args: Self, __args_2: Ptr<ostream>) = __invoke_generate_exported_macros_assembler_closure_generate_exported_macros_assembler_closure);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<ReportAllUnusedMacrosClosure> as InvokeReleaseUpToClosure<string, Ptr<string>>: __invoke(__args: Self, __args_2: Ptr<string>) -> bool = __invoke_report_all_unused_macros_closure);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<NameOverloadsClosure_3> as InvokeOptimizeCfgClosure<ExternMacro, Ptr<Ptr<ExternMacro>>>: __invoke(__args: Self, __args_2: Ptr<ExternMacro>) -> bool = crate::src::torque::copies::lib::type_traits::__invoke_name_overloads_closure);
#[cfg(feature = "torque_base")]
rt::forward!(Ptr<NameOverloadsClosure_4> as InvokeNewInstanceClosure<Ptr<ExternMacro>, Ptr<Ptr<ExternMacro>>>: __invoke(__args: Self, __args_2: Ptr<ExternMacro>) -> bool = __invoke_name_overloads_closure_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<EmptyClosure> as InvokeAllOfClosure<usize, Ptr<usize>>: __invoke(__args: Self, __args_2: usize) -> bool = __invoke_empty_closure);

#[cfg(feature = "v8")]
impl algorithm::Invoke<ValueType, Ptr<ValueType>> for ValueType {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(ValueType) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_value_type(__args, __args_2)
    }
}

impl InvokeU32<pair<u32, u32>, pair<u32, i32>, Ptr<pair<u32, u32>>, Ptr<pair<u32, i32>>> for pair<u32, u32> {
    #[inline(always)]
    unsafe fn __invoke(
        __args: impl Fn(pair<u32, u32>, pair<u32, u32>) -> bool + Copy,
        __args_2: Self,
        __args_3: pair<u32, i32>,
    ) -> bool {
        __invoke_u32(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl InvokeOnAddedClosure<WasmExport, WasmExport, Ptr<WasmExport>, Ptr<WasmExport>>
    for Ptr<DecodeExportSectionClosure>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: WasmExport, __args_3: WasmExport) -> bool {
        __invoke_decode_export_section_closure(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<ImplSetMoreFunctionsCanBeSerializedCallbackClosure> as InvokeHandleReplacementFieldClosure<shared_ptr<NativeModule>, Ptr<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>, Ptr<shared_ptr<NativeModule>>, ()>: __invoke(__args: Self, __args_2: shared_ptr<NativeModule>) = __invoke_set_more_functions_can_be_serialized_callback_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure> as InvokeHandleReplacementFieldClosure<shared_ptr<NativeModule>, Ptr<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>, Ptr<shared_ptr<NativeModule>>, ()>: __invoke(__args: Self, __args_2: shared_ptr<NativeModule>) = __invoke_set_more_functions_can_be_serialized_callback_closure_2);
#[cfg(feature = "v8")]
rt::forward!(u32 as InvokeTargetFlagEntry<usize, Ptr<u32>, Ptr<usize>>: __invoke(__args: impl Fn(u32, usize) -> bool + Copy, __args_2: Self, __args_3: usize) -> bool = __invoke_u32_usize);
#[cfg(feature = "cctest")]
rt::forward!(Ptr<TestFastApiCallsStringClosure_4> as InvokeTestFastApiCallsStringClosure: __invoke(__args: Self) -> i32 = __invoke_test_fast_api_calls_string_closure_4);
#[cfg(feature = "cctest")]
rt::forward!(Ptr<TestFastApiCallsStringClosure_5> as InvokeTestFastApiCallsStringClosure: __invoke(__args: Self) -> i32 = __invoke_test_fast_api_calls_string_closure_5);
#[cfg(feature = "cctest")]
rt::forward!(Ptr<TestFastApiCallsStringClosure_6> as InvokeTestFastApiCallsStringClosure_2: __invoke(__args: Self) -> i32 = __invoke_test_fast_api_calls_string_closure_6);
#[cfg(feature = "cctest")]
rt::forward!(Ptr<TestFastApiCallsStringClosure_7> as InvokeTestFastApiCallsStringClosure_2: __invoke(__args: Self) -> i32 = __invoke_test_fast_api_calls_string_closure_7);
#[cfg(feature = "cctest")]
rt::forward!(Ptr<TestAllocateNameDictionaryClosure> as InvokeFn<Ptr<CodeStubAssembler>, TNode<IntPtrT>, TNode<NameDictionary>, Ptr<TestAllocateNameDictionaryClosure>, Ptr<CodeStubAssembler>, TNode<IntPtrT>, 0>: __invoke(__args: Self, __args_2: Ptr<CodeStubAssembler>, __args_3: TNode<IntPtrT>) -> TNode<NameDictionary> = __invoke_test_allocate_name_dictionary_closure);
#[cfg(feature = "cctest")]
rt::forward!(Ptr<TestAllocateOrderedNameDictionaryClosure> as InvokeFn<Ptr<CodeStubAssembler>, TNode<IntPtrT>, TNode<OrderedNameDictionary>, Ptr<TestAllocateOrderedNameDictionaryClosure>, Ptr<CodeStubAssembler>, TNode<IntPtrT>, 0>: __invoke(__args: Self, __args_2: Ptr<CodeStubAssembler>, __args_3: TNode<IntPtrT>) -> TNode<OrderedNameDictionary> = __invoke_test_allocate_ordered_name_dictionary_closure);
#[cfg(feature = "cctest")]
rt::forward!(Ptr<TestAllocateOrderedHashSetClosure> as InvokeFn<Ptr<CodeStubAssembler>, TNode<IntPtrT>, TNode<OrderedHashSet>, Ptr<TestAllocateOrderedHashSetClosure>, Ptr<CodeStubAssembler>, TNode<IntPtrT>, 0>: __invoke(__args: Self, __args_2: Ptr<CodeStubAssembler>, __args_3: TNode<IntPtrT>) -> TNode<OrderedHashSet> = __invoke_test_allocate_ordered_hash_set_closure);
#[cfg(feature = "cctest")]
rt::forward!(Ptr<TestAllocateOrderedHashMapClosure> as InvokeFn<Ptr<CodeStubAssembler>, TNode<IntPtrT>, TNode<OrderedHashMap>, Ptr<TestAllocateOrderedHashMapClosure>, Ptr<CodeStubAssembler>, TNode<IntPtrT>, 0>: __invoke(__args: Self, __args_2: Ptr<CodeStubAssembler>, __args_3: TNode<IntPtrT>) -> TNode<OrderedHashMap> = __invoke_test_allocate_ordered_hash_map_closure);
#[cfg(feature = "cctest")]
rt::forward!(Ptr<CallFunctionWithStackPointerChecksClosure> as InvokeHandleReplacementFieldClosure<TNode<IntPtrT>, Ptr<CallFunctionWithStackPointerChecksClosure>, TNode<IntPtrT>, ()>: __invoke(__args: Self, __args_2: TNode<IntPtrT>) = __invoke_call_function_with_stack_pointer_checks_closure);
#[cfg(feature = "cctest")]
rt::forward!(Ptr<TestArgumentsForEachClosure> as InvokeHandleReplacementFieldClosure<TNode<JSAny>, Ptr<TestArgumentsForEachClosure>, TNode<JSAny>, ()>: __invoke(__args: Self, __args_2: TNode<JSAny>) = __invoke_test_arguments_for_each_closure);
#[cfg(feature = "cctest")]
rt::forward!(Ptr<ProcessSymbolClosure> as InvokeCompactMicrotaskQueuesClosure<SymbolVectorElem, Ptr<SymbolVectorElem>>: __invoke(__args: Self, __args_2: Ptr<SymbolVectorElem>) -> bool = __invoke_process_symbol_closure);
#[cfg(feature = "tests")]
rt::forward!(Ptr<CodeAssemblerTesterClosure_4> as InvokeTryEmitInlineSmiCompareClosure<Builtin, Handle_2<Code>, Handle_2<Code>>: __invoke(__args: Self, __args_2: Builtin, __args_3: Handle_2<Code>) = __invoke_builtin);
#[cfg(feature = "tests")]
rt::forward!(Ptr<CodeAssemblerTesterClosure> as InvokeTestBodyClosure<Ptr<Zone>, Ptr<CallDescriptor>, Ptr<CodeAssemblerTesterClosure>, Ptr<Zone>, 0>: __invoke(__args: Self, __args_2: Ptr<Zone>) -> Ptr<CallDescriptor> = __invoke_zone);
#[cfg(feature = "tests")]
rt::forward!(Ptr<CodeAssemblerTesterClosure_5> as InvokeTryEmitInlineSmiCompareClosure<Builtin, Handle_2<Code>, Handle_2<Code>>: __invoke(__args: Self, __args_2: Builtin, __args_3: Handle_2<Code>) = __invoke_builtin_2);
#[cfg(feature = "tests")]
rt::forward!(Ptr<CodeAssemblerTesterClosure_2> as InvokeTestBodyClosure<Ptr<Zone>, Ptr<CallDescriptor>, Ptr<CodeAssemblerTesterClosure_2>, Ptr<Zone>, 0>: __invoke(__args: Self, __args_2: Ptr<Zone>) -> Ptr<CallDescriptor> = __invoke_zone_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<CodeAssemblerTesterClosure_6> as InvokeTryEmitInlineSmiCompareClosure<Builtin, Handle_2<Code>, Handle_2<Code>>: __invoke(__args: Self, __args_2: Builtin, __args_3: Handle_2<Code>) = __invoke_code_assembler_tester_closure_builtin);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<CodeAssemblerTesterClosure_3> as InvokeTestBodyClosure<Ptr<Zone>, Ptr<CallDescriptor>, Ptr<CodeAssemblerTesterClosure_3>, Ptr<Zone>, 0>: __invoke(__args: Self, __args_2: Ptr<Zone>) -> Ptr<CallDescriptor> = __invoke_code_assembler_tester_closure_zone);
#[cfg(feature = "testing")]
rt::forward!(Ptr<CreateContextClosure> as InvokeHandleReplacementFieldClosure<Ptr<InspectorIsolateData>, Ptr<CreateContextClosure>, Ptr<InspectorIsolateData>, ()>: __invoke(__args: Self, __args_2: Ptr<InspectorIsolateData>) = __invoke_create_context_closure);
#[cfg(feature = "testing")]
rt::forward!(Ptr<ConnectSessionClosure> as InvokeHandleReplacementFieldClosure<Ptr<InspectorIsolateData>, Ptr<ConnectSessionClosure>, Ptr<InspectorIsolateData>, ()>: __invoke(__args: Self, __args_2: Ptr<InspectorIsolateData>) = __invoke_connect_session_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure> as InvokeHandleReplacementFieldClosure<Ptr<CompiledWasmModule>, Ptr<WasmStreamingMoreFunctionsCanBeSerializedCallbackClosure>, CompiledWasmModule, ()>: __invoke(__args: Self, __args_2: Ptr<CompiledWasmModule>) = __invoke_wasm_streaming_more_functions_can_be_serialized_callback_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure> as thread::Invoke: __invoke(__args: Self) = __invoke_test_body_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_2> as thread::Invoke: __invoke(__args: Self) = __invoke_test_body_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_3> as thread::Invoke: __invoke(__args: Self) = __invoke_test_body_closure_3);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ApiWasmTestWasmModuleCompilationMultiThreadedTestTestBodyClosure_4> as thread::Invoke: __invoke(__args: Self) = __invoke_test_body_closure_4);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure> as InvokeFindOrderedHashTableEntryForSmiKeyClosure<Ptr<Isolate>, GCType, GCCallbackFlags>: __invoke(__args: Self, __args_2: Ptr<Isolate>, __args_3: GCType, __args_4: GCCallbackFlags) = __invoke_test_body_closure_ref_gc_callback_flags);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<GCCallbacksTestDisallowJSObjectModificationTestTestBodyClosure_2> as InvokeFindOrderedHashTableEntryForSmiKeyClosure<Ptr<Isolate>, GCType, GCCallbackFlags>: __invoke(__args: Self, __args_2: Ptr<Isolate>, __args_3: GCType, __args_4: GCCallbackFlags) = __invoke_test_body_closure_ref_gc_callback_flags_2);

impl algorithm::Invoke<i32, Ptr<i32>> for i32 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(i32) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_closure_6(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl algorithm::Invoke<MemoryRange, Ptr<MemoryRange>> for MemoryRange {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(MemoryRange) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_memory_range(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(pair<LocationOperand, LocationOperand> as algorithm::Invoke<pair<LocationOperand, LocationOperand>, Ptr<pair<LocationOperand, LocationOperand>>>: __invoke(__args: impl Fn(pair<LocationOperand, LocationOperand>) -> bool + Copy, __args_2: Self) -> bool = __invoke_location_operand);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<SpeculativeNumberEqualClosure> as InvokeHandleReplacementFieldClosure<Ptr<node::Node>, Ptr<SpeculativeNumberEqualClosure>, Ptr<node::Node>, ()>: __invoke(__args: Self, __args_2: Ptr<node::Node>) = __invoke_speculative_number_equal_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<JSEqualClosure> as InvokeHandleReplacementFieldClosure<Ptr<node::Node>, Ptr<JSEqualClosure>, Ptr<node::Node>, ()>: __invoke(__args: Self, __args_2: Ptr<node::Node>) = __invoke_js_equal_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TestSloppyEqualityFactoryOperatorChangeClosure> as InvokeHandleReplacementFieldClosure<Ptr<node::Node>, Ptr<TestSloppyEqualityFactoryOperatorChangeClosure>, Ptr<node::Node>, ()>: __invoke(__args: Self, __args_2: Ptr<node::Node>) = __invoke_operator_change_closure_operator_change_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TestSloppyEqualityFactoryOperatorChangeClosure_2> as InvokeFn<Ptr<node::Node>, Ptr<ObservableNodeState>, NodeObserverObservation, Ptr<TestSloppyEqualityFactoryOperatorChangeClosure_2>, Ptr<node::Node>, Ptr<ObservableNodeState>, 0>: __invoke(__args: Self, __args_2: Ptr<node::Node>, __args_3: Ptr<ObservableNodeState>) -> NodeObserverObservation = __invoke_operator_change_closure_observable_node_state);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance> as InvokeHashNodeClosure<V<Word32>, Ptr<LoopUnrollingAnalyzerSmallLoopTestExactLoopIterCountTestTestBodyClosureTestInstance>, 0, (), ()>: __invoke(__args: Self) -> V<Word32> = __invoke_test_body_closure_ref);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance> as InvokeHashNodeClosure<V<Word32>, Ptr<LoopUnrollingAnalyzerLargeLoopTestLargeLoopIterCountTestTestBodyClosureTestInstance>, 0, (), ()>: __invoke(__args: Self) -> V<Word32> = __invoke_test_body_closure_ref_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance> as InvokeHashNodeClosure<V<Word32>, Ptr<LoopUnrollingAnalyzerOverflowTestLargeLoopIterCountTestTestBodyClosureTestInstance>, 0, (), ()>: __invoke(__args: Self) -> V<Word32> = __invoke_test_body_closure_ref_3);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance> as InvokeHashNodeClosure<V<Word32>, Ptr<LoopUnrollingAnalyzerPartialUnrollTestPartialUnrollCountTestTestBodyClosureTestInstance>, 0, (), ()>: __invoke(__args: Self) -> V<Word32> = __invoke_test_body_closure_ref_4);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure> as Invoke<Ptr<MicrotaskQueueTestEnqueueAndRunTestTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_5);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure> as Invoke<Ptr<MicrotaskQueueTestSetMicrotasksPolicyTestTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_6);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<MicrotaskQueueTestBufferGrowthTestTestBodyClosure> as Invoke<Ptr<MicrotaskQueueTestBufferGrowthTestTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_7);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2> as Invoke<Ptr<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_2>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_8);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3> as Invoke<Ptr<MicrotaskQueueTestBufferGrowthTestTestBodyClosure_3>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_9);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure> as Invoke<Ptr<MicrotaskQueueTestMicrotasksScopeTestTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_10);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure> as thread::Invoke: __invoke(__args: Self) = __invoke_test_body_closure_5);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ConcurrentMarkingTestWeakTableOnStackDuringConcurrentMarkingIsStrongifiedTestTestBodyClosure_2> as thread::Invoke: __invoke(__args: Self) = __invoke_test_body_closure_6);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure> as Invoke<Ptr<CrossThreadPersistentTestRetainWeaklyOnDifferentThreadTestTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_11);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure> as Invoke<Ptr<CrossThreadPersistentTestDestroyRacingWithGCTestTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_12);

impl algorithm::Invoke<u8, Ptr<i8>> for i8 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(u8) -> bool + Copy, __args_2: Self) -> bool { __invoke_i8(__args, __args_2) }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_13);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_2>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_14);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrderTestTestBodyClosure_3>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_15);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_16);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_2>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_17);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostDelayedTaskOrder2TestTestBodyClosure_3>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_18);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_19);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_2>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_20);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostAfterTerminateTestTestBodyClosure_3>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_21);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_22);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestStartsAThreadForEachBusyOneTestTestBodyClosure_2>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_23);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_24);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestDelayedTaskIsNoIdleThreadTestTestBodyClosure_2>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_25);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_26);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestNoRoomForAnotherThreadTestTestBodyClosure_2>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_27);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestNewThreadsCannotWriteCodeTestTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_28);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<PostingThreadRunClosure> as Invoke<Ptr<PostingThreadRunClosure>>: __invoke(__args: Self) = crate::test_::unittests::copies::lib::type_traits::__invoke_run_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_29);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_2>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_30);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderTestTestBodyClosure_3>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_31);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_32);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_2>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_33);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_3>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_34);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_4>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_35);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5> as Invoke<Ptr<DefaultWorkerThreadsTaskRunnerUnittestPostTaskOrderMultipleWorkersTestTestBodyClosure_5>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_36);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure> as InvokeHandleReplacementFieldClosure<usize, Ptr<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure>, usize, ()>: __invoke(__args: Self, __args_2: usize) = __invoke_test_body_closure_ref_usize);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2> as InvokeHandleReplacementFieldClosure<usize, Ptr<SignalAndMutexTestSignalsPlusMutexesTestTestBodyClosure_2>, usize, ()>: __invoke(__args: Self, __args_2: usize) = __invoke_test_body_closure_ref_usize_2);

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<Ptr<TestSequence<T>>, Ptr<TestAllocationClosure<T>>, Ptr<TestSequence<T>>, ()>
    for Ptr<TestAllocationClosure<T>>
where
    TestSequence<T>: CheckCounts + VerifyHeap,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_allocation_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<Ptr<TestSequence<T>>, Ptr<TestSimpleAddClosure<T>>, Ptr<TestSequence<T>>, ()>
    for Ptr<TestSimpleAddClosure<T>>
where
    TestSequence<T>: CheckCounts + CheckKeyAbsent + Add + CheckDataAtKey,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_simple_add_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<Ptr<TestSequence<T>>, Ptr<TestSimpleUpdateClosure<T>>, Ptr<TestSequence<T>>, ()>
    for Ptr<TestSimpleUpdateClosure<T>>
where
    TestSequence<T>: Add + UpdateByKey + CheckDataAtKey + CheckCounts,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_simple_update_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<Ptr<TestSequence<T>>, Ptr<TestSimpleDeleteClosure<T>>, Ptr<TestSequence<T>>, ()>
    for Ptr<TestSimpleDeleteClosure<T>>
where
    TestSequence<T>: Add + DeleteByKey + CheckKeyAbsent + CheckDataAtKey + CheckCounts,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_simple_delete_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<
        Ptr<TestSequence<T>>,
        Ptr<TestAddAtBoundariesClosure<T>>,
        Ptr<TestSequence<T>>,
        (),
    > for Ptr<TestAddAtBoundariesClosure<T>>
where
    TestSequence<T>: CheckCounts + Add + CheckDataAtKey,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_add_at_boundaries_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<
        Ptr<TestSequence<T>>,
        Ptr<TestUpdateAtBoundariesClosure<T>>,
        Ptr<TestSequence<T>>,
        (),
    > for Ptr<TestUpdateAtBoundariesClosure<T>>
where
    TestSequence<T>: CheckCounts + Add + UpdateByKey + CheckDataAtKey,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_update_at_boundaries_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<
        Ptr<TestSequence<T>>,
        Ptr<TestDeleteAtBoundariesClosure<T>>,
        Ptr<TestSequence<T>>,
        (),
    > for Ptr<TestDeleteAtBoundariesClosure<T>>
where
    TestSequence<T>: CheckCounts + Add + DeleteByKey + CheckKeyAbsent,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_delete_at_boundaries_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<
        Ptr<TestSequence<T>>,
        Ptr<TestOverwritePresentAtBoundariesClosure<T>>,
        Ptr<TestSequence<T>>,
        (),
    > for Ptr<TestOverwritePresentAtBoundariesClosure<T>>
where
    TestSequence<T>: CheckCounts + Add + CheckDataAtKey,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_overwrite_present_at_boundaries_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<
        Ptr<TestSequence<T>>,
        Ptr<SharedSwissTableTestsTestEmptyClosure<T>>,
        Ptr<TestSequence<T>>,
        (),
    > for Ptr<SharedSwissTableTestsTestEmptyClosure<T>>
where
    TestSequence<T>: CheckKeyAbsent,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_empty_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<
        Ptr<TestSequence<T>>,
        Ptr<SharedSwissTableTestsTestEmptyClosure_2<T>>,
        Ptr<TestSequence<T>>,
        (),
    > for Ptr<SharedSwissTableTestsTestEmptyClosure_2<T>>
where
    TestSequence<T>: Add + CheckDataAtKey + CheckCounts,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_empty_closure_2::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<
        Ptr<TestSequence<T>>,
        Ptr<SharedSwissTableTestsTestEmptyClosure_3<T>>,
        Ptr<TestSequence<T>>,
        (),
    > for Ptr<SharedSwissTableTestsTestEmptyClosure_3<T>>
where
    TestSequence<T>: CheckEnumerationOrder,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_empty_closure_3::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<
        Ptr<TestSequence<T>>,
        Ptr<SharedSwissTableTestsTestEmptyClosure_4<T>>,
        Ptr<TestSequence<T>>,
        (),
    > for Ptr<SharedSwissTableTestsTestEmptyClosure_4<T>>
where
    TestSequence<T>: RehashInplace + CheckCounts + VerifyHeap,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_empty_closure_4::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<
        Ptr<TestSequence<T>>,
        Ptr<SharedSwissTableTestsTestEmptyClosure_5<T>>,
        Ptr<TestSequence<T>>,
        (),
    > for Ptr<SharedSwissTableTestsTestEmptyClosure_5<T>>
where
    TestSequence<T>: Shrink + CheckCounts + VerifyHeap,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_empty_closure_5::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<Ptr<TestSequence<T>>, Ptr<TestResize1Closure<T>>, Ptr<TestSequence<T>>, ()>
    for Ptr<TestResize1Closure<T>>
where
    TestSequence<T>: Add + DeleteByKey + CheckCounts + CheckDataAtKey + VerifyHeap,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_resize1_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<Ptr<TestSequence<T>>, Ptr<TestResize2Closure<T>>, Ptr<TestSequence<T>>, ()>
    for Ptr<TestResize2Closure<T>>
where
    TestSequence<T>: Add + CheckCounts,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_resize2_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<
        Ptr<TestSequence<T>>,
        Ptr<TestAtFullCapacityClosure<T>>,
        Ptr<TestSequence<T>>,
        (),
    > for Ptr<TestAtFullCapacityClosure<T>>
where
    TestSequence<T>: Add + CheckCounts + CheckDataAtKey + CheckEnumerationOrder + CheckKeyAbsent,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_at_full_capacity_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<Ptr<TestSequence<T>>, Ptr<TestSameH2Closure<T>>, Ptr<TestSequence<T>>, ()>
    for Ptr<TestSameH2Closure<T>>
where
    TestSequence<T>: Add + CheckDataAtKey + DeleteByKey + CheckHasKey + CheckKeyAbsent,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_same_h2_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<Ptr<TestSequence<T>>, Ptr<TestReAddSameKeyClosure<T>>, Ptr<TestSequence<T>>, ()>
    for Ptr<TestReAddSameKeyClosure<T>>
where
    TestSequence<T>: Add + DeleteByKey + CheckDataAtKey + CheckEnumerationOrder,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_re_add_same_key_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<
        Ptr<TestSequence<T>>,
        Ptr<TestBeyondInitialGroupClosure<T>>,
        Ptr<TestSequence<T>>,
        (),
    > for Ptr<TestBeyondInitialGroupClosure<T>>
where
    TestSequence<T>: Add + CheckDataAtKey + DeleteByKey,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_beyond_initial_group_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<
        Ptr<TestSequence<T>>,
        Ptr<TestRehashInplaceClosure<T>>,
        Ptr<TestSequence<T>>,
        (),
    > for Ptr<TestRehashInplaceClosure<T>>
where
    TestSequence<T>: Add + DeleteByKey + CheckCounts + RehashInplace + CheckDataAtKey + CheckEnumerationOrder,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_rehash_inplace_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<Ptr<TestSequence<T>>, Ptr<TestShrinkClosure<T>>, Ptr<TestSequence<T>>, ()>
    for Ptr<TestShrinkClosure<T>>
where
    TestSequence<T>: Add + Shrink + CheckDataAtKey + CheckEnumerationOrder + CheckCounts + VerifyHeap,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_shrink_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<
        Ptr<TestSequence<T>>,
        Ptr<TestShrinkToInitialClosure<T>>,
        Ptr<TestSequence<T>>,
        (),
    > for Ptr<TestShrinkToInitialClosure<T>>
where
    TestSequence<T>: Shrink + CheckCounts,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_shrink_to_initial_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InvokeHandleReplacementFieldClosure<
        Ptr<TestSequence<T>>,
        Ptr<TestShrinkOnDeleteClosure<T>>,
        Ptr<TestSequence<T>>,
        (),
    > for Ptr<TestShrinkOnDeleteClosure<T>>
where
    TestSequence<T>: Add + DeleteByKey + CheckCounts,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestSequence<T>>) {
        __invoke_test_shrink_on_delete_closure::<T>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValueSerializerTestWithHostObjectClosure> as InvokeTestBodyClosure<Ptr<Isolate>, bool, Ptr<ValueSerializerTestWithHostObjectClosure>, Ptr<Isolate>, 0>: __invoke(__args: Self, __args_2: Ptr<Isolate>) -> bool = __invoke_value_serializer_test_with_host_object_closure_value_serializer_test_with_host_object_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValueSerializerTestWithHostObjectClosure_2> as InvokeFn<Ptr<Isolate>, Local<v8_object::Object>, Maybe<bool>, Ptr<ValueSerializerTestWithHostObjectClosure_2>, Ptr<Isolate>, Local<v8_object::Object>, 0>: __invoke(__args: Self, __args_2: Ptr<Isolate>, __args_3: Local<v8_object::Object>) -> Maybe<bool> = __invoke_value_serializer_test_with_host_object_closure_object);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure> as InvokeFn<Ptr<Isolate>, Local<v8_object::Object>, Maybe<bool>, Ptr<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure>, Ptr<Isolate>, Local<v8_object::Object>, 0>: __invoke(__args: Self, __args_2: Ptr<Isolate>, __args_3: Local<v8_object::Object>) -> Maybe<bool> = __invoke_test_body_closure_ref_test_body_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2> as InvokeTestBodyClosure<Ptr<Isolate>, Local<v8_object::Object>, Ptr<ValueSerializerTestWithHostObjectRoundTripUint32TestTestBodyClosure_2>, Ptr<Isolate>, 0>: __invoke(__args: Self, __args_2: Ptr<Isolate>) -> Local<v8_object::Object> = __invoke_test_body_closure_ref_isolate);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure> as InvokeFn<Ptr<Isolate>, Local<v8_object::Object>, Maybe<bool>, Ptr<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure>, Ptr<Isolate>, Local<v8_object::Object>, 0>: __invoke(__args: Self, __args_2: Ptr<Isolate>, __args_3: Local<v8_object::Object>) -> Maybe<bool> = __invoke_test_body_closure_ref_test_body_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2> as InvokeTestBodyClosure<Ptr<Isolate>, Local<v8_object::Object>, Ptr<ValueSerializerTestWithHostObjectRoundTripUint64TestTestBodyClosure_2>, Ptr<Isolate>, 0>: __invoke(__args: Self, __args_2: Ptr<Isolate>) -> Local<v8_object::Object> = __invoke_test_body_closure_ref_isolate_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure> as InvokeFn<Ptr<Isolate>, Local<v8_object::Object>, Maybe<bool>, Ptr<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure>, Ptr<Isolate>, Local<v8_object::Object>, 0>: __invoke(__args: Self, __args_2: Ptr<Isolate>, __args_3: Local<v8_object::Object>) -> Maybe<bool> = __invoke_test_body_closure_ref_test_body_closure_3);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2> as InvokeTestBodyClosure<Ptr<Isolate>, Local<v8_object::Object>, Ptr<ValueSerializerTestWithHostObjectRoundTripDoubleTestTestBodyClosure_2>, Ptr<Isolate>, 0>: __invoke(__args: Self, __args_2: Ptr<Isolate>) -> Local<v8_object::Object> = __invoke_test_body_closure_ref_isolate_3);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure> as InvokeFn<Ptr<Isolate>, Local<v8_object::Object>, Maybe<bool>, Ptr<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure>, Ptr<Isolate>, Local<v8_object::Object>, 0>: __invoke(__args: Self, __args_2: Ptr<Isolate>, __args_3: Local<v8_object::Object>) -> Maybe<bool> = __invoke_test_body_closure_ref_test_body_closure_4);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2> as InvokeTestBodyClosure<Ptr<Isolate>, Local<v8_object::Object>, Ptr<ValueSerializerTestWithHostObjectRoundTripRawBytesTestTestBodyClosure_2>, Ptr<Isolate>, 0>: __invoke(__args: Self, __args_2: Ptr<Isolate>) -> Local<v8_object::Object> = __invoke_test_body_closure_ref_isolate_4);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure> as InvokeTestBodyClosure<Ptr<Isolate>, Local<v8_object::Object>, Ptr<ValueSerializerTestWithHostObjectDecodeSimpleHostObjectTestTestBodyClosure>, Ptr<Isolate>, 0>: __invoke(__args: Self, __args_2: Ptr<Isolate>) -> Local<v8_object::Object> = __invoke_test_body_closure_ref_isolate_5);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4> as InvokeFn<Ptr<Isolate>, Local<v8_object::Object>, Maybe<bool>, Ptr<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_4>, Ptr<Isolate>, Local<v8_object::Object>, 0>: __invoke(__args: Self, __args_2: Ptr<Isolate>, __args_3: Local<v8_object::Object>) -> Maybe<bool> = __invoke_test_body_closure_ref_test_body_closure_5);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2> as InvokeFn<Ptr<Isolate>, Local<v8_object::Object>, Maybe<bool>, Ptr<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure_2>, Ptr<Isolate>, Local<v8_object::Object>, 0>: __invoke(__args: Self, __args_2: Ptr<Isolate>, __args_3: Local<v8_object::Object>) -> Maybe<bool> = __invoke_test_body_closure_ref_test_body_closure_6);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4> as InvokeFn<Ptr<Isolate>, Local<v8_object::Object>, Maybe<bool>, Ptr<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_4>, Ptr<Isolate>, Local<v8_object::Object>, 0>: __invoke(__args: Self, __args_2: Ptr<Isolate>, __args_3: Local<v8_object::Object>) -> Maybe<bool> = __invoke_test_body_closure_ref_test_body_closure_7);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure> as InvokeFn<Ptr<Isolate>, Local<v8_object::Object>, Maybe<bool>, Ptr<ValueSerializerTestWithLimitedMemoryFailIfNoMemoryInWriteHostObjectTestTestBodyClosure>, Ptr<Isolate>, Local<v8_object::Object>, 0>: __invoke(__args: Self, __args_2: Ptr<Isolate>, __args_3: Local<v8_object::Object>) -> Maybe<bool> = __invoke_test_body_closure_ref_test_body_closure_8);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ArbitraryFlagsClosure> as InvokeTestBodyClosure<Flags<i32, i32, i32>, bool, Ptr<ArbitraryFlagsClosure>, Ptr<Flags<i32, i32, i32>>, 0>: __invoke(__args: Self, __args_2: Flags<i32, i32, i32>) -> bool = __invoke_arbitrary_flags_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LanguageServerMessageGotoDefinitionTestTestBodyClosure> as InvokeHandleReplacementFieldClosure<Ptr<JsonValue>, Ptr<LanguageServerMessageGotoDefinitionTestTestBodyClosure>, JsonValue, ()>: __invoke(__args: Self, __args_2: Ptr<JsonValue>) = __invoke_test_body_closure_ref_json_value);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2> as InvokeHandleReplacementFieldClosure<Ptr<JsonValue>, Ptr<LanguageServerMessageGotoDefinitionTestTestBodyClosure_2>, JsonValue, ()>: __invoke(__args: Self, __args_2: Ptr<JsonValue>) = __invoke_test_body_closure_ref_json_value_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure> as InvokeHandleReplacementFieldClosure<Ptr<JsonValue>, Ptr<LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure>, JsonValue, ()>: __invoke(__args: Self, __args_2: Ptr<JsonValue>) = __invoke_test_body_closure_ref_json_value_3);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure> as InvokeHandleReplacementFieldClosure<Ptr<JsonValue>, Ptr<LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure>, JsonValue, ()>: __invoke(__args: Self, __args_2: Ptr<JsonValue>) = __invoke_test_body_closure_ref_json_value_4);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure> as InvokeHandleReplacementFieldClosure<Ptr<JsonValue>, Ptr<LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure>, JsonValue, ()>: __invoke(__args: Self, __args_2: Ptr<JsonValue>) = __invoke_test_body_closure_ref_json_value_5);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure> as InvokeHandleReplacementFieldClosure<Ptr<JsonValue>, Ptr<LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure>, JsonValue, ()>: __invoke(__args: Self, __args_2: Ptr<JsonValue>) = __invoke_test_body_closure_ref_json_value_6);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LanguageServerMessageInitializeRequestTestTestBodyClosure> as InvokeHandleReplacementFieldClosure<Ptr<JsonValue>, Ptr<LanguageServerMessageInitializeRequestTestTestBodyClosure>, JsonValue, ()>: __invoke(__args: Self, __args_2: Ptr<JsonValue>) = __invoke_test_body_closure_ref_json_value_7);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure> as InvokeHandleReplacementFieldClosure<Ptr<JsonValue>, Ptr<LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure>, JsonValue, ()>: __invoke(__args: Self, __args_2: Ptr<JsonValue>) = __invoke_test_body_closure_ref_json_value_8);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure> as InvokeHandleReplacementFieldClosure<Ptr<JsonValue>, Ptr<LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure>, JsonValue, ()>: __invoke(__args: Self, __args_2: Ptr<JsonValue>) = __invoke_test_body_closure_ref_json_value_9);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TestModuleSharingBetweenIsolatesClosure> as InvokeHandleReplacementFieldClosure<Ptr<shared_ptr<NativeModule>>, Ptr<TestModuleSharingBetweenIsolatesClosure>, shared_ptr<NativeModule>, ()>: __invoke(__args: Self, __args_2: Ptr<shared_ptr<NativeModule>>) = __invoke_test_module_sharing_between_isolates_closure);

#[cfg(feature = "unittests")]
impl algorithm::Invoke<Float32, Ptr<Float32>> for Float32 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(Float32) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_float32(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure> as InvokeTestBodyClosure<Ptr<Graph>, bool, Ptr<RunWasmSimdTestRunWasmTurbofanShuffleToS256Load8x8UTestTestBodyClosure>, Ptr<Graph>, 0>: __invoke(__args: Self, __args_2: Ptr<Graph>) -> bool = __invoke_test_body_closure_ref_graph);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<RunWasmI32ShrUOnDifferentRegistersClosure> as InvokeRunWasmI32ShrUOnDifferentRegistersClosure: __invoke(__args: Self, __args_2: i32, __args_3: i32, __args_4: Ptr<bool>) -> u32 = __invoke_run_wasm_i32_shr_u_on_different_registers_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<RunWasmI32DivUOnDifferentRegistersClosure> as InvokeRunWasmI32ShrUOnDifferentRegistersClosure: __invoke(__args: Self, __args_2: i32, __args_3: i32, __args_4: Ptr<bool>) -> u32 = __invoke_run_wasm_i32_div_u_on_different_registers_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<RunWasmI32RemUOnDifferentRegistersClosure> as InvokeRunWasmI32ShrUOnDifferentRegistersClosure: __invoke(__args: Self, __args_2: i32, __args_3: i32, __args_4: Ptr<bool>) -> u32 = __invoke_run_wasm_i32_rem_u_on_different_registers_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<RunWasmI64ShrUOnDifferentRegistersClosure> as InvokeRunWasmI64ShrUOnDifferentRegistersClosure: __invoke(__args: Self, __args_2: isize, __args_3: isize, __args_4: Ptr<bool>) -> usize = __invoke_run_wasm_i64_shr_u_on_different_registers_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<RunWasmI64DivUOnDifferentRegistersClosure> as InvokeRunWasmI64ShrUOnDifferentRegistersClosure: __invoke(__args: Self, __args_2: isize, __args_3: isize, __args_4: Ptr<bool>) -> usize = __invoke_run_wasm_i64_div_u_on_different_registers_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<RunWasmI64RemUOnDifferentRegistersClosure> as InvokeRunWasmI64ShrUOnDifferentRegistersClosure: __invoke(__args: Self, __args_2: isize, __args_3: isize, __args_4: Ptr<bool>) -> usize = __invoke_run_wasm_i64_rem_u_on_different_registers_closure);

#[cfg(feature = "unittests")]
impl algorithm::Invoke<Simd128, Ptr<Simd128>> for Simd128 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(Simd128) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_simd128(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure> as InvokeHandleReplacementFieldClosure<shared_ptr<NativeModule>, Ptr<RunStreamTestMoreFunctionsCanBeSerializedCallbackClosure>, Ptr<shared_ptr<NativeModule>>, ()>: __invoke(__args: Self, __args_2: shared_ptr<NativeModule>) = __invoke_run_stream_test_more_functions_can_be_serialized_callback_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure> as InvokeHandleReplacementFieldClosure<shared_ptr<NativeModule>, Ptr<RunStreamTestMoreFunctionsCanBeSerializedCallbackWithTimeoutClosure>, Ptr<shared_ptr<NativeModule>>, ()>: __invoke(__args: Self, __args_2: shared_ptr<NativeModule>) = __invoke_run_stream_test_more_functions_can_be_serialized_callback_with_timeout_closure);

#[cfg(feature = "unittests")]
impl<T: Copy> InvokePrintClosure<T, Ptr<T>> for Ptr<ValTypePrintClosure>
where
    ValTypePrintClosure: CallWithNumType<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) { __invoke_print_closure::<T>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> InvokePrintClosure<T, Ptr<T>> for Ptr<FieldTypePrintClosure>
where
    Ptr<ostream>: OpShlNumType<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) { __invoke_print_closure_2::<T>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> variant::Invoke<T, Ptr<T>> for Ptr<PrintFunctionTypeClosure>
where
    Ptr<ostream>: type_canonicalization_fuzztest::OpShl<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) { __invoke_print_function_type_closure::<T>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> variant::Invoke<T, Ptr<T>> for Ptr<SubTypeFixupClosure>
where
    SubTypeFixupClosure: CallWithArrayTypeMut_3<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) { __invoke_fixup_closure::<T>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> variant::Invoke<T, Ptr<T>> for Ptr<SubTypeFixupClosure_2>
where
    SubTypeFixupClosure_2: CallWithArrayTypeMut_2<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) { __invoke_fixup_closure_2::<T>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> variant::Invoke<T, Ptr<T>> for Ptr<CanonicalizeIndexesClosure>
where
    CanonicalizeIndexesClosure: CallWithArrayTypeMut<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) { __invoke_canonicalize_indexes_closure::<T>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> variant::Invoke<T, Ptr<T>> for Ptr<BuildTypeClosure>
where
    BuildTypeClosure: CallWithArrayType<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) { __invoke_build_type_closure::<T>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure> as InvokeHandleReplacementFieldClosure<Ptr<NewIsolateScope>, Ptr<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure>, Ptr<NewIsolateScope>, ()>: __invoke(__args: Self, __args_2: Ptr<NewIsolateScope>) = __invoke_test_body_closure_ref_new_isolate_scope);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2> as InvokeHandleReplacementFieldClosure<Ptr<NewIsolateScope>, Ptr<WasmSharedEngineTestRunThreadedExecutionTestTestBodyClosure_2>, Ptr<NewIsolateScope>, ()>: __invoke(__args: Self, __args_2: Ptr<NewIsolateScope>) = __invoke_test_body_closure_ref_new_isolate_scope_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure> as InvokeHandleReplacementFieldClosure<Ptr<NewIsolateScope>, Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure>, Ptr<NewIsolateScope>, ()>: __invoke(__args: Self, __args_2: Ptr<NewIsolateScope>) = __invoke_test_body_closure_ref_new_isolate_scope_3);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2> as InvokeHandleReplacementFieldClosure<Ptr<NewIsolateScope>, Ptr<WasmSharedEngineTestRunThreadedTierUpTestTestBodyClosure_2>, Ptr<NewIsolateScope>, ()>: __invoke(__args: Self, __args_2: Ptr<NewIsolateScope>) = __invoke_test_body_closure_ref_new_isolate_scope_4);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TSSimd256VerifyScopeClosure> as InvokeHandleReplacementFieldClosure<Ptr<Graph>, Ptr<TSSimd256VerifyScopeClosure>, Ptr<Graph>, ()>: __invoke(__args: Self, __args_2: Ptr<Graph>) = __invoke_ts_simd256_verify_scope_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<HashtableFreeFunctionsAccessEraseIfClosure> as InvokeGetBufferSizeAndAlignmentForClosure<Ptr<ctrl_t>, Ptr<rt::c_void>>: __invoke(__args: Self, __args_2: Ptr<ctrl_t>, __args_3: Ptr<rt::c_void>) = __invoke_erase_if_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<InvokeMockClosure> as InvokeGetBufferSizeAndAlignmentForClosure<FastTypeIdType, Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>>: __invoke(__args: Self, __args_2: FastTypeIdType, __args_3: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>) = __invoke_invoke_mock_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ListRegisteredTestsClosure> as InvokeHandleReplacementFieldClosure<Ptr<FuzzTest>, Ptr<ListRegisteredTestsClosure>, Ptr<FuzzTest>, ()>: __invoke(__args: Self, __args_2: Ptr<FuzzTest>) = __invoke_list_registered_tests_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<RunSpecifiedFuzzTestClosure> as InvokeHandleReplacementFieldClosure<Ptr<FuzzTest>, Ptr<RunSpecifiedFuzzTestClosure>, Ptr<FuzzTest>, ()>: __invoke(__args: Self, __args_2: Ptr<FuzzTest>) = __invoke_run_specified_fuzz_test_closure);

#[cfg(feature = "unittests")]
impl<X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    InvokeInitClosureSimd128With2Args<
        AggregateOfImplInitClosure<X, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2>,
        Y,
        Z,
        T2,
        T2_2,
        Ptr<Y>,
        Ptr<Z>,
        Ptr<T2>,
        Ptr<T2_2>,
    > for Ptr<tuple_4<T, U, V, W>>
where
    AggregateOfImplInitClosure<X, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2>:
        CallWith4Inner<T, U, V, W, Y, Z, T2, T2_2>,
{
    #[inline(always)]
    unsafe fn __invoke(
        ret: Self,
        __args: Ptr<AggregateOfImplInitClosure<X, { RequireCustomCorpusType::No as i32 }, Y, Z, T2, T2_2>>,
        __args_2: Ptr<Y>,
        __args_3: Ptr<Z>,
        __args_4: Ptr<T2>,
        __args_5: Ptr<T2_2>,
    ) {
        __invoke_init_closure_ref_ref::<T, U, V, W, X, Y, Z, T2, T2_2>(
            ret, __args, __args_2, __args_3, __args_4, __args_5,
        )
    }
}

#[cfg(feature = "unittests")]
impl<W: Copy, const N: i32, X: Copy, Y: Copy, Z: Copy, T: Copy, U: Copy, V: Copy>
    InvokeInitClosureSimd128WithArgs<AggregateOfImplInitClosure_3<W, N, X, Y, Z>, X, Y, Z, Ptr<X>, Ptr<Y>, Ptr<Z>>
    for Ptr<tuple<T, U, V>>
where
    AggregateOfImplInitClosure_3<W, N, X, Y, Z>: CallWith3InnerPatternNode<T, U, V, X, Y, Z>,
{
    #[inline(always)]
    unsafe fn __invoke(
        ret: Self,
        __args: Ptr<AggregateOfImplInitClosure_3<W, N, X, Y, Z>>,
        __args_2: Ptr<X>,
        __args_3: Ptr<Y>,
        __args_4: Ptr<Z>,
    ) {
        __invoke_init_closure_init_closure::<T, U, V, W, N, X, Y, Z>(ret, __args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, const N: i32, V: Copy, W: Copy, T: Copy>
    InvokeInitClosureSimd128<AggregateOfImplInitClosure_2<U, N, V, W>, V, W, Ptr<V>, Ptr<W>> for Ptr<T>
where
    AggregateOfImplInitClosure_2<U, N, V, W>: CallWith2Inner<T, V, W>,
{
    #[inline(always)]
    unsafe fn __invoke(
        ret: Self,
        __args: Ptr<AggregateOfImplInitClosure_2<U, N, V, W>>,
        __args_2: Ptr<V>,
        __args_3: Ptr<W>,
    ) {
        __invoke_init_closure_ref_init_closure::<T, U, N, V, W>(ret, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, const N: i32, V: Copy, T: Copy> InvokeInitClosure<AggregateOfImplInitClosure_4<U, N, V>, V, Ptr<V>>
    for Ptr<T>
where
    AggregateOfImplInitClosure_4<U, N, V>: CallWithInnerModule<T, V>,
{
    #[inline(always)]
    unsafe fn __invoke(ret: Self, __args: Ptr<AggregateOfImplInitClosure_4<U, N, V>>, __args_2: Ptr<V>) {
        __invoke_init_closure_2::<T, U, N, V>(ret, __args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, T: Copy, const N: i32>
    InvokeResolveAllClosure<Ptr<U>, V, AggregateOfImplInitClosure_4<T, N, U>, Ptr<U>, (), 0, 0, 0>
    for Ptr<AggregateOfImplInitClosure_4<T, N, U>>
where
    AggregateOfImplInitClosure_4<T, N, U>: CallWithInnerI32<U, V>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<U>) -> V { __invoke_init_closure_4::<T, N, U, V>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, T: Copy> InvokeI32<U, V, W, Ptr<U>, Ptr<V>, 0, ()>
    for Ptr<AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::Yes as i32 }, U, V>>
where
    AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::Yes as i32 }, U, V>:
        CallWith2InnerDriverActionKind<U, V, W>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<U>, __args_3: Ptr<V>) -> W {
        __invoke_init_closure_ref_init_closure_2::<T, U, V, W>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AggregateOfImplInitClosureThenSettleKind> as InvokeInitClosureI32<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>, ElementOfImplCorpusType, ElementOfImplCorpusType, u8, Ptr<ElementOfImpl<ThenSettleKind>>, Ptr<ElementOfImpl<OpKind>>, Ptr<ArbitraryImpl<u8>>>: __invoke(__args: Self, __args_2: Ptr<ElementOfImpl<ThenSettleKind>>, __args_3: Ptr<ElementOfImpl<OpKind>>, __args_4: Ptr<ArbitraryImpl<u8>>) -> tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8> = __invoke_init_closure_then_settle_kind);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AggregateOfImplInitClosureU8InRangeImpl> as InvokeInitClosureU8<InRangeImpl<u8>, array<u8, 16>, Ptr<InRangeImpl<u8>>>: __invoke(__args: Self, __args_2: Ptr<InRangeImpl<u8>>, __args_3: Ptr<InRangeImpl<u8>>, __args_4: Ptr<InRangeImpl<u8>>, __args_5: Ptr<InRangeImpl<u8>>, __args_6: Ptr<InRangeImpl<u8>>, __args_7: Ptr<InRangeImpl<u8>>, __args_8: Ptr<InRangeImpl<u8>>, __args_9: Ptr<InRangeImpl<u8>>, __args_10: Ptr<InRangeImpl<u8>>, __args_11: Ptr<InRangeImpl<u8>>, __args_12: Ptr<InRangeImpl<u8>>, __args_13: Ptr<InRangeImpl<u8>>, __args_14: Ptr<InRangeImpl<u8>>, __args_15: Ptr<InRangeImpl<u8>>, __args_16: Ptr<InRangeImpl<u8>>, __args_17: Ptr<InRangeImpl<u8>>) -> array<u8, 16> = __invoke_init_closure_u8_in_range_impl);

#[cfg(feature = "unittests")]
impl<V: Copy, W: Copy, T: Copy, U: Copy>
    InvokeResolveAllClosure<Ptr<V>, W, ReversibleMapImplInitClosure<T, U, V>, Ptr<V>, (), 0, 0, 0>
    for Ptr<ReversibleMapImplInitClosure<T, U, V>>
where
    ReversibleMapImplInitClosure<T, U, V>: CallWithInnerU32<V, W>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<V>) -> W { __invoke_init_closure_5::<T, U, V, W>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, T: Copy> InvokeInitClosure<MapImplInitClosure<U, V>, V, Ptr<V>> for Ptr<T>
where
    MapImplInitClosure<U, V>: CallWithInnerString<T, V>,
{
    #[inline(always)]
    unsafe fn __invoke(ret: Self, __args: Ptr<MapImplInitClosure<U, V>>, __args_2: Ptr<V>) {
        __invoke_init_closure_3::<T, U, V>(ret, __args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, T: Copy> InvokeResolveAllClosure<Ptr<U>, V, MapImplInitClosure<T, U>, Ptr<U>, (), 0, 0, 0>
    for Ptr<MapImplInitClosure<T, U>>
where
    MapImplInitClosure<T, U>: CallWithInner<U, V>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<U>) -> V { __invoke_init_closure::<T, U, V>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T: Copy>
    InvokeInitClosureI32<U, V, W, X, Y, Z, Ptr<U>, Ptr<V>, Ptr<W>>
    for Ptr<MapImplInitClosure_2<ConstructorOfClosure<T, U, V, W>, U, V, W>>
where
    MapImplInitClosure_2<ConstructorOfClosure<T, U, V, W>, U, V, W>: CallWith3Inner<U, V, W, X, Y, Z>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<U>, __args_3: Ptr<V>, __args_4: Ptr<W>) -> tuple<X, Y, Z> {
        __invoke_init_closure_init_closure_2::<T, U, V, W, X, Y, Z>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<TupleElementOfImplCorpusTypeVariantList> as InvokeInitClosureSimd128WithArgs<MapImplInitClosureU32, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32, Ptr<VariantOfImplFunctionType>, Ptr<ArbitraryImplBool>, Ptr<OneOfImplU32>>: __invoke(ret: Self, __args: Ptr<MapImplInitClosureU32>, __args_2: Ptr<VariantOfImplFunctionType>, __args_3: Ptr<ArbitraryImplBool>, __args_4: Ptr<OneOfImplU32>) = __invoke_init_closure_function_type);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<NextStateClosure> as InvokeU8<StateTransition, vector<i16, allocator<i16>>, Ptr<StateTransition>, Ptr<vector<i16, allocator<i16>>>>: __invoke(__args: Self, __args_2: Ptr<StateTransition>, __args_3: Ptr<vector<i16, allocator<i16>>>) -> bool = __invoke_next_state_closure);

#[cfg(feature = "unittests")]
impl<V: Copy, T: Copy, U: Copy> InvokeTestClosure<V, Ptr<V>> for Ptr<FixtureDriverTestClosure<T, U>>
where
    FixtureDriverTestClosure<T, U>: CallWithArgsString<V, Ptr<V>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<V>) { __invoke_test_closure::<T, U, V>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl<V: Copy, W: Copy, T: Copy, U: Copy> InvokeIncClosure<V, W, Ptr<V>, Ptr<W>> for Ptr<FixtureDriverTestClosure<T, U>>
where
    FixtureDriverTestClosure<T, U>: CallWith2ArgsI32<V, W, Ptr<V>, Ptr<W>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<V>, __args_3: Ptr<W>) {
        __invoke_test_closure_ref_test_closure::<T, U, V, W>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl<W: Copy, X: Copy, T: Copy, U: Copy, V: Copy> InvokeIncClosure<W, X, Ptr<W>, Ptr<X>>
    for Ptr<FixtureDriverTestClosure_2<Option<unsafe fn(T, U)>, V>>
where
    FixtureDriverTestClosure_2<Option<unsafe fn(T, U)>, V>: CallWith2ArgsString<W, X, Ptr<W>, Ptr<X>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<W>, __args_3: Ptr<X>) {
        __invoke_test_closure_ref_test_closure_2::<T, U, V, W, X>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<FixtureDriverTestClosure_2<Option<unsafe fn(*mut string)>, TupleStringBasicStringI8>> as InvokeTestClosure<string, Ptr<string>>: __invoke(__args: Self, __args_2: Ptr<string>) = crate::test_::unittests::copies::lib::type_traits::__invoke_test_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<RegisterFuzzTestsAsGoogleTestsClosure> as InvokeHandleReplacementFieldClosure<Ptr<FuzzTest>, Ptr<RegisterFuzzTestsAsGoogleTestsClosure>, Ptr<FuzzTest>, ()>: __invoke(__args: Self, __args_2: Ptr<FuzzTest>) = __invoke_register_fuzz_tests_as_google_tests_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<GTestTestAdaptorTestBodyClosure> as Invoke<Ptr<GTestTestAdaptorTestBodyClosure>>: __invoke(__args: Self) = __invoke_test_body_closure_ref_37);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TryReadCorpusFromFilesClosure> as InvokePrintCorpusValueClosure<string_view, optional_2<i32>, Ptr<FuzzTestFuzzerImplInput>, FuzzTestFuzzerImplInput>: __invoke(__args: Self, __args_2: string_view, __args_3: optional_2<i32>, __args_4: Ptr<FuzzTestFuzzerImplInput>) = __invoke_try_read_corpus_from_files_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<PopulateFromSeedsClosure> as InvokePrintCorpusValueClosure<string_view, optional_2<i32>, Ptr<FuzzTestFuzzerImplInput>, FuzzTestFuzzerImplInput>: __invoke(__args: Self, __args_2: string_view, __args_3: optional_2<i32>, __args_4: Ptr<FuzzTestFuzzerImplInput>) = __invoke_populate_from_seeds_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<RunInUnitTestModeClosure> as InvokeExecuteMainThreadWhileParkedClosure<RunInUnitTestModeClosure>: __invoke(__args: Self) = __invoke_run_in_unit_test_mode_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<RunOneInputClosure> as InvokeExecuteMainThreadWhileParkedClosure<RunOneInputClosure>: __invoke(__args: Self) = __invoke_run_one_input_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<RunInFuzzingModeClosure> as InvokeExecuteMainThreadWhileParkedClosure<RunInFuzzingModeClosure>: __invoke(__args: Self) = __invoke_run_in_fuzzing_mode_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<HandleCrashClosure> as InvokeFindGenericClosure<Ptr<OldSignalHandler>, Ptr<OldSignalHandler>>: __invoke(__args: Self, __args_2: Ptr<OldSignalHandler>) -> bool = __invoke_handle_crash_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ReadReproducerToMinimizeClosure> as InvokePrintCorpusValueClosure<string_view, optional_2<i32>, Ptr<FuzzTestFuzzerImplInput>, FuzzTestFuzzerImplInput>: __invoke(__args: Self, __args_2: string_view, __args_3: optional_2<i32>, __args_4: Ptr<FuzzTestFuzzerImplInput>) = __invoke_read_reproducer_to_minimize_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<MinimizeCorpusIfInMinimizationModeClosure> as InvokePrintCorpusValueClosure<string_view, optional_2<i32>, Ptr<FuzzTestFuzzerImplInput>, FuzzTestFuzzerImplInput>: __invoke(__args: Self, __args_2: string_view, __args_3: optional_2<i32>, __args_4: Ptr<FuzzTestFuzzerImplInput>) = __invoke_minimize_corpus_if_in_minimization_mode_closure);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> InvokeInitClosure<FromCorpusClosure<T>, U, Ptr<U>> for Ptr<IRObject>
where
    FromCorpusClosure<T>: CallWithElem<U>,
{
    #[inline(always)]
    unsafe fn __invoke(ret: Self, __args: Ptr<FromCorpusClosure<T>>, __args_2: Ptr<U>) {
        __invoke_from_corpus_closure_from_corpus_closure::<T, U>(ret, __args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> InvokeInitClosureSimd128<FromCorpusClosure<T>, U, V, Ptr<U>, Ptr<V>> for Ptr<IRObject>
where
    FromCorpusClosure<T>: CallWith2Elem<U, V>,
{
    #[inline(always)]
    unsafe fn __invoke(ret: Self, __args: Ptr<FromCorpusClosure<T>>, __args_2: Ptr<U>, __args_3: Ptr<V>) {
        __invoke_from_corpus_closure::<T, U, V>(ret, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<OptionalI32TupleBool> as InvokeInitClosureSimd128With2Args<IRObjectToCorpusClosure<TupleI32I32U8Allocator>, optional_2<i32>, optional_2<i32>, OptionalU8Vector, optional_2<bool>, Ptr<optional_2<i32>>, Ptr<optional_2<i32>>, Ptr<OptionalU8Vector>, Ptr<optional_2<bool>>>: __invoke(ret: Self, __args: Ptr<IRObjectToCorpusClosure<TupleI32I32U8Allocator>>, __args_2: Ptr<optional_2<i32>>, __args_3: Ptr<optional_2<i32>>, __args_4: Ptr<OptionalU8Vector>, __args_5: Ptr<optional_2<bool>>) = __invoke_to_corpus_closure_bool);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<OptionalI32TupleU8> as InvokeInitClosureSimd128WithArgs<IRObjectToCorpusClosure<TupleI32I32U8>, optional_2<i32>, optional_2<i32>, OptionalU8Vector, Ptr<optional_2<i32>>, Ptr<optional_2<i32>>, Ptr<OptionalU8Vector>>: __invoke(ret: Self, __args: Ptr<IRObjectToCorpusClosure<TupleI32I32U8>>, __args_2: Ptr<optional_2<i32>>, __args_3: Ptr<optional_2<i32>>, __args_4: Ptr<OptionalU8Vector>) = __invoke_to_corpus_closure_to_corpus_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<IRObjectToCorpusClosure<tuple_1_2>> as InvokeResolveAllClosure<Ptr<optional_2<i32>>, OptionalI32Tuple, IRObjectToCorpusClosure<tuple_1_2>, Ptr<optional_2<i32>>, (), 0, 0, 0>: __invoke(__args: Self, __args_2: Ptr<optional_2<i32>>) -> OptionalI32Tuple = __invoke_to_corpus_closure_i32);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    InvokeInitClosureSimd128<
        IRObjectToCorpusClosure<T>,
        optional<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        V,
        Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
        Ptr<V>,
    > for Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>
where
    IRObjectToCorpusClosure<T>:
        CallWith2Part<T, U, V, optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
{
    #[inline(always)]
    unsafe fn __invoke(
        ret: Self,
        __args: Ptr<IRObjectToCorpusClosure<T>>,
        __args_2: Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
        __args_3: Ptr<V>,
    ) {
        __invoke_to_corpus_closure::<T, U, V>(ret, __args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<OptionalStringTupleI8> as InvokeInitClosure<IRObjectToCorpusClosure<TupleStringBasicStringI8>, OptionalStringBasicString, Ptr<OptionalStringBasicString>>: __invoke(ret: Self, __args: Ptr<IRObjectToCorpusClosure<TupleStringBasicStringI8>>, __args_2: Ptr<OptionalStringBasicString>) = __invoke_to_corpus_closure_string);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<IRObjectToCorpusClosure<array<u8, 16>>> as InvokeInitClosureU8<optional_2<u8>, optional_3<array<u8, 16>>, Ptr<optional_2<u8>>>: __invoke(__args: Self, __args_2: Ptr<optional_2<u8>>, __args_3: Ptr<optional_2<u8>>, __args_4: Ptr<optional_2<u8>>, __args_5: Ptr<optional_2<u8>>, __args_6: Ptr<optional_2<u8>>, __args_7: Ptr<optional_2<u8>>, __args_8: Ptr<optional_2<u8>>, __args_9: Ptr<optional_2<u8>>, __args_10: Ptr<optional_2<u8>>, __args_11: Ptr<optional_2<u8>>, __args_12: Ptr<optional_2<u8>>, __args_13: Ptr<optional_2<u8>>, __args_14: Ptr<optional_2<u8>>, __args_15: Ptr<optional_2<u8>>, __args_16: Ptr<optional_2<u8>>, __args_17: Ptr<optional_2<u8>>) -> optional_3<array<u8, 16>> = __invoke_to_corpus_closure_u8);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy>
    InvokePrintCorpusValueClosure<FormatRawSink, usize, string_view, string_view>
    for Ptr<AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, U, V, W>, U>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: FormatRawSink, __args_3: usize, __args_4: string_view) {
        __invoke_print_corpus_value_closure::<T, N, U, V, W>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    InvokePrintCorpusValueClosure<FormatRawSink, usize, string_view, string_view>
    for Ptr<
        AggregatePrinterPrintCorpusValueClosureNo<
            AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, U, V, W, X, Y>,
            U,
            V,
            W,
            X,
        >,
    >
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: FormatRawSink, __args_3: usize, __args_4: string_view) {
        __invoke_print_corpus_value_closure_3::<T, U, V, W, X, Y>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy>
    InvokePrintCorpusValueClosure<FormatRawSink, usize, string_view, string_view>
    for Ptr<AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, U, V, W, X>, U, V>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: FormatRawSink, __args_3: usize, __args_4: string_view) {
        __invoke_print_corpus_value_closure_2::<T, N, U, V, W, X>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    InvokePrintCorpusValueClosure<FormatRawSink, usize, string_view, string_view>
    for Ptr<
        AggregatePrinterPrintCorpusValueClosureNo_2<
            AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, U, V, W, X, Y, Z>,
            U,
            V,
            W,
        >,
    >
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: FormatRawSink, __args_3: usize, __args_4: string_view) {
        __invoke_print_corpus_value_closure_4::<T, U, V, W, X, Y, Z>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode> as InvokePrintCorpusValueClosure<FormatRawSink, usize, string_view, string_view>: __invoke(__args: Self, __args_2: FormatRawSink, __args_3: usize, __args_4: string_view) = crate::test_::unittests::copies::lib::type_traits::__invoke_print_corpus_value_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl> as InvokePrintCorpusValueClosure<FormatRawSink, usize, string_view, string_view>: __invoke(__args: Self, __args_2: FormatRawSink, __args_3: usize, __args_4: string_view) = crate::test_::unittests::copies::lib::type_traits::__invoke_print_corpus_value_closure_3);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AggregatePrinterPrintCorpusValueClosureU8> as InvokePrintCorpusValueClosure<FormatRawSink, usize, string_view, string_view>: __invoke(__args: Self, __args_2: FormatRawSink, __args_3: usize, __args_4: string_view) = crate::test_::unittests::copies::lib::type_traits::__invoke_print_corpus_value_closure);

#[cfg(feature = "benchmarks")]
impl<T: Copy> InvokeAddNegatedPowersClosure<T, Ptr<T>> for Ptr<AddNegatedPowersClosure<T>>
where
    AddNegatedPowersClosure<T>: CallWithI32<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) { __invoke_add_negated_powers_closure::<T>(__args, __args_2) }
}

#[cfg(feature = "testing")]
impl InvokeOnAddedClosure<Ptr<TestInfo>, Ptr<TestInfo>, Ptr<Ptr<TestInfo>>, Ptr<Ptr<TestInfo>>>
    for Ptr<TestSuiteRunClosure>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<TestInfo>, __args_3: Ptr<TestInfo>) -> bool {
        __invoke_run_closure(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(bool as algorithm::Invoke<bool, Ptr<bool>>: __invoke(__args: impl Fn(bool) -> bool + Copy, __args_2: Self) -> Self = __invoke_bool);

impl<V: Copy, _Args1: Copy, T: Copy, U: Copy> InvokeFindGenericClosure<V, _Args1> for Ptr<FindGenericClosure<T, U>>
where
    FindGenericClosure<T, U>: CallWithVal<V, _Args1>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: V) -> bool {
        __invoke_find_generic_closure::<_Args1, T, U, V>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<GenerateClosure> as InvokeAddNegatedPowersClosure<u32, Ptr<u32>>: __invoke(__args: Self, __args_2: Ptr<u32>) = __invoke_generate_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MaxElementCallClosure> as InvokeGetArgumentValuesAsTupleClosure<isize, isize, bool, Ptr<MaxElementCallClosure>, Ptr<isize>, Ptr<isize>, (), 0, 0, 0, 0, 0, 0>: __invoke(__args: Self, __args_2: isize, __args_3: isize) -> bool = __invoke_call_closure_isize);

#[cfg(feature = "tests")]
impl<T: Copy, U: Copy> InvokeHandleReplacementFieldClosure<T, HandleReplacementFieldClosure, U, ()>
    for Ptr<HandleReplacementFieldClosure>
where
    HandleReplacementFieldClosure: CallWithArg<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T) { __invoke_handle_replacement_field_closure::<T>(__args, __args_2) }
}

#[cfg(feature = "tests")]
impl<T: Copy, U: Copy>
    InvokeHashEqHash<T, u32, SubstituteArgIdClosure, U, (), (), (), (), (), (), (), (), (), (), (), ()>
    for Ptr<SubstituteArgIdClosure>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T) -> u32 { __invoke_substitute_arg_id_closure::<T>(__args, __args_2) }
}

impl<V: Copy, W: Copy, T: Copy, U: Copy> InvokeI8<V, W, T, MakeFromTupleClosure<T, Ptr<U>>, Ptr<V>, Ptr<W>>
    for Ptr<MakeFromTupleClosure<T, Ptr<U>>>
where
    MakeFromTupleClosure<T, Ptr<U>>: CallWith3ArgsAndArgs<V, W, T, Ptr<V>, Ptr<W>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: V, __args_3: W, __args_4: W) -> T {
        __invoke_make_from_tuple_closure_ref::<T, U, V, W>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    InvokeGetArgumentValuesAsTupleClosure<
        T,
        T,
        UniformDistributionWrapper<T, U>,
        MakeFromTupleClosure<UniformDistributionWrapper<T, U>, Ptr<V>>,
        Ptr<T>,
        Ptr<T>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
    > for Ptr<MakeFromTupleClosure<UniformDistributionWrapper<T, U>, Ptr<V>>>
where
    U: uniform_helper::New<T>,
    IntervalClosedOpenTag: UniformUpperBound<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: T) -> UniformDistributionWrapper<T, U> {
        __invoke_make_from_tuple_closure_make_from_tuple_closure::<T, U, V>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> InvokeResolveAllClosure<f64, T, MakeFromTupleClosure<T, Ptr<TupleF64>>, Ptr<f64>, (), 0, 0, 0>
    for Ptr<MakeFromTupleClosure<T, Ptr<TupleF64>>>
where
    T: NewWithMean,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: f64) -> T { __invoke_make_from_tuple_closure_f64::<T>(__args, __args_2) }
}

#[cfg(feature = "v8")]
impl<const N: usize, U: Copy, T: Copy> InvokeGenericConstructClosure<Ptr<__alt<N, U>>, Ptr<__alt<N, U>>, ()>
    for Ptr<DestroyClosure<T>>
where
    __alt<N, U>: Destroy_2,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<__alt<N, U>>) {
        __invoke_destroy_closure::<T, N, U>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl<W: Copy, _Args1: Copy, T: Copy, U: Copy, V: Copy, X: Copy> InvokeGenericConstructClosure<W, _Args1, X>
    for Ptr<GenericConstructClosure<T, U, V>>
where
    GenericConstructClosure<T, U, V>: CallWithRhsAlt<W, _Args1, X>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: W) {
        __invoke_generic_construct_closure::<_Args1, T, U, V, W, X>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(pair<i32, i32> as algorithm::Invoke<pair<i32, i32>, Ptr<pair<i32, i32>>>: __invoke(__args: impl Fn(pair<i32, i32>) -> bool + Copy, __args_2: Self) -> bool = __invoke_i32);

impl<T: Copy, U: Copy, const N: bool, const M: usize, V: Copy>
    InvokeHashEqHash<usize, usize, Ptr<HashKey<T, U, N, M, V>>, usize, (), (), (), (), (), (), (), (), (), (), (), ()>
    for Ptr<HashKey<T, U, N, M, V>>
where
    HashKey<T, U, N, M, V>: CallWithSeed,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: usize) -> usize { __invoke_hash_key::<T, U, N, M, V>(__args, __args_2) }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> InvokeFn<T, U, V, W, X, Y, 0>
    for Option<unsafe fn(T, U) -> V>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U) -> V {
        __invoke_2::<T, U, V>(__args, __args_2, __args_3)
    }
}

impl<T: Copy> InvokeTestBodyClosure<Ptr<T>, bool, Ptr<Option<unsafe fn(*const T) -> bool>>, Ptr<T>, 0>
    for Option<unsafe fn(*const T) -> bool>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) -> bool { __invoke_fn_ref_2::<T>(__args, __args_2) }
}

impl<T: Copy> InvokeEqualTo<Ptr<T>, Ptr<T>, Ptr<Option<unsafe fn(*const T, *const T) -> bool>>, Ptr<T>, Ptr<T>>
    for Option<unsafe fn(*const T, *const T) -> bool>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>, __args_3: Ptr<T>) -> bool {
        __invoke_fn_ref_4::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(InstanceType) -> bool> as InvokeTestBodyClosure<InstanceType, bool, Ptr<Option<unsafe fn(InstanceType) -> bool>>, InstanceType, 0>: __invoke(__args: Self, __args_2: InstanceType) -> bool = __invoke_fn_instance_type);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(u8) -> bool> as InvokeTestBodyClosure<VariableMode, bool, Ptr<Option<unsafe fn(u8) -> bool>>, VariableMode, 0>: __invoke(__args: Self, __args_2: VariableMode) -> bool = __invoke_fn_variable_mode);
#[cfg(feature = "v8")]
rt::forward!(Ptr<rt::MemberFn> as InvokeAnalyzeClosure<Ptr<CanonicalEquality>, Ptr<CanonicalType>, Ptr<CanonicalType>, bool, Ptr<Ptr<CanonicalEquality>>, Ptr<CanonicalType>, Ptr<CanonicalType>>: __invoke(__args: Self, __args_2: Ptr<CanonicalEquality>, __args_3: Ptr<CanonicalType>, __args_4: Ptr<CanonicalType>) -> bool = __invoke_member_canonical_equality);
#[cfg(feature = "v8")]
rt::forward!(Ptr<rt::MemberFn> as InvokeAnalyzeClosure<Ptr<CanonicalEquality>, CanonicalValueType, CanonicalValueType, bool, Ptr<Ptr<CanonicalEquality>>, Ptr<CanonicalValueType>, Ptr<CanonicalValueType>>: __invoke(__args: Self, __args_2: Ptr<CanonicalEquality>, __args_3: CanonicalValueType, __args_4: CanonicalValueType) -> bool = __invoke_member_ref::<CanonicalEquality, CanonicalValueType, CanonicalValueType, bool, u32>);
#[cfg(feature = "builtins")]
rt::forward!(Ptr<rt::MemberFn> as InvokeAnalyzeClosure<Ptr<ArrayBuiltinsAssembler>, TNode<Object>, TNode<UintPtrT>, TNode<JSAny>, Ptr<ArrayBuiltinsAssembler>, TNode<Object>, TNode<UintPtrT>>: __invoke(__args: Self, __args_2: Ptr<ArrayBuiltinsAssembler>, __args_3: TNode<Object>, __args_4: TNode<UintPtrT>) -> TNode<JSAny> = __invoke_member_ref::<ArrayBuiltinsAssembler, TNode<Object>, TNode<UintPtrT>, TNode<JSAny>, usize>);
#[cfg(feature = "v8")]
rt::forward!(Ptr<WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure> as InvokeGetBufferSizeAndAlignmentForClosure<usize, i32>: __invoke(__args: Self, __args_2: usize, __args_3: i32) = __invoke_build_wasm_stack_entry_wrapper_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2> as InvokeGetBufferSizeAndAlignmentForClosure<usize, i32>: __invoke(__args: Self, __args_2: usize, __args_3: i32) = __invoke_build_wasm_stack_entry_wrapper_closure_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<OutOfLineAllocateImplClosure> as functional::Invoke<Ptr<rt::c_void>>: __invoke(__args: Self) -> Ptr<rt::c_void> = __invoke_out_of_line_allocate_impl_closure);

#[cfg(feature = "v8")]
impl<T: Copy> functional::Invoke<bool> for Ptr<NewJSDispatchHandleClosure<T>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> bool { __invoke_new_js_dispatch_handle_closure::<T>(__args) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<AllocateExternalBackingStoreClosure> as functional::Invoke<Ptr<rt::c_void>>: __invoke(__args: Self) -> Ptr<rt::c_void> = __invoke_allocate_external_backing_store_closure);

#[cfg(feature = "v8")]
impl<const N: u8>
    InvokeHashEqHash<
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        BranchResult,
        Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<N>>,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<N>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<BranchBuilder<MaglevGraphBuilder>>) -> BranchResult {
        __invoke_build_virtual_arguments_object_closure_branch_builder::<N>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<const N: u8> functional::Invoke<Ptr<SmiConstant>>
    for Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<N>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> Ptr<SmiConstant> {
        __invoke_build_virtual_arguments_object_closure_build_virtual_arguments_object_closure::<N>(__args)
    }
}

#[cfg(feature = "v8")]
impl<const N: u8> functional::Invoke<Ptr<ValueNode>>
    for Ptr<MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<N>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> Ptr<ValueNode> {
        __invoke_build_virtual_arguments_object_closure_build_virtual_arguments_object_closure_2::<N>(__args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<MaglevGraphBuilderTryBuildNewConsStringClosure> as functional::Invoke<Ptr<ValueNode>>: __invoke(__args: Self) -> Ptr<ValueNode> = __invoke_try_build_new_cons_string_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MaglevGraphBuilderTryBuildNewConsStringClosure_2> as functional::Invoke<Ptr<ValueNode>>: __invoke(__args: Self) -> Ptr<ValueNode> = __invoke_try_build_new_cons_string_closure_2);

#[cfg(feature = "v8")]
impl<const N: u8>
    InvokeHashEqHash<
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        BranchResult,
        Ptr<MaglevGraphBuilderVisitCompareOperationClosure<N>>,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for Ptr<MaglevGraphBuilderVisitCompareOperationClosure<N>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<BranchBuilder<MaglevGraphBuilder>>) -> BranchResult {
        __invoke_visit_compare_operation_closure_branch_builder::<N>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<const N: u8> functional::Invoke<Ptr<RootConstant>> for Ptr<MaglevGraphBuilderVisitCompareOperationClosure_3<N>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> Ptr<RootConstant> {
        __invoke_visit_compare_operation_closure_visit_compare_operation_closure::<N>(__args)
    }
}

#[cfg(feature = "v8")]
impl<const N: u8> functional::Invoke<ReduceResult> for Ptr<MaglevGraphBuilderVisitCompareOperationClosure_4<N>>
where
    FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32>: function_ref::New<
            MaglevGraphBuilderVisitCompareOperationClosure_2<N>,
            Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<N>>,
        >,
    FunctionRef<unsafe fn(usize) -> ReduceResult>: function_ref::New<
            MaglevGraphBuilderVisitCompareOperationClosure_5<N>,
            Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<N>>,
        > + function_ref::New<
            MaglevGraphBuilderVisitCompareOperationClosure_6<N>,
            Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<N>>,
        >,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult {
        __invoke_visit_compare_operation_closure_visit_compare_operation_closure_2::<N>(__args)
    }
}

#[cfg(feature = "v8")]
impl<const N: u8>
    InvokeHashEqHash<
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        BranchResult,
        Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<N>>,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for Ptr<MaglevGraphBuilderVisitCompareOperationClosure_2<N>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<BranchBuilder<MaglevGraphBuilder>>) -> BranchResult {
        __invoke_visit_compare_operation_closure_branch_builder_2::<N>(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl<const N: u8> functional::Invoke<ReduceResult> for Ptr<MaglevGraphBuilderVisitCompareOperationClosure_5<N>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult {
        __invoke_visit_compare_operation_closure_visit_compare_operation_closure_3::<N>(__args)
    }
}

#[cfg(feature = "v8")]
impl<const N: u8> functional::Invoke<Ptr<RootConstant>> for Ptr<MaglevGraphBuilderVisitCompareOperationClosure_6<N>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> Ptr<RootConstant> {
        __invoke_visit_compare_operation_closure_visit_compare_operation_closure_4::<N>(__args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure> as InvokeHashEqHash<Ptr<BranchBuilder<MaglevGraphBuilder>>, BranchResult, Ptr<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure>, Ptr<BranchBuilder<MaglevGraphBuilder>>, (), (), (), (), (), (), (), (), (), (), (), ()>: __invoke(__args: Self, __args_2: Ptr<BranchBuilder<MaglevGraphBuilder>>) -> BranchResult = __invoke_try_reduce_type_of_closure_branch_builder);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2> as functional::Invoke<Ptr<ValueNode>>: __invoke(__args: Self) -> Ptr<ValueNode> = __invoke_try_reduce_type_of_closure_try_reduce_type_of_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3> as functional::Invoke<Ptr<ValueNode>>: __invoke(__args: Self) -> Ptr<ValueNode> = __invoke_try_reduce_type_of_closure_try_reduce_type_of_closure_2);

#[cfg(feature = "v8")]
impl functional::Invoke<ReduceResult> for Ptr<TryBuildNamedAccessClosure> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_try_build_named_access_closure(__args) }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<TryBuildElementAccessOnStringClosure> as functional::Invoke<Ptr<RootConstant>>: __invoke(__args: Self) -> Ptr<RootConstant> = __invoke_try_build_element_access_on_string_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<TryBuildElementAccessOnTypedArrayClosure> as functional::Invoke<Ptr<RootConstant>>: __invoke(__args: Self) -> Ptr<RootConstant> = __invoke_try_build_element_access_on_typed_array_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BuildElementLoadOnJSArrayOrJSObjectClosure> as functional::Invoke<Ptr<RootConstant>>: __invoke(__args: Self) -> Ptr<RootConstant> = __invoke_build_element_load_on_js_array_or_js_object_closure);

#[cfg(feature = "v8")]
impl
    InvokeHashEqHash<
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        BranchResult,
        Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure>,
        Ptr<BranchBuilder<MaglevGraphBuilder>>,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<BranchBuilder<MaglevGraphBuilder>>) -> BranchResult {
        __invoke_try_build_proxy_property_access_closure_branch_builder(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl functional::Invoke<ReduceResult> for Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult {
        __invoke_try_build_proxy_property_access_closure_try_build_proxy_property_access_closure(__args)
    }
}

#[cfg(feature = "v8")]
impl functional::Invoke<ReduceResult> for Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult {
        __invoke_try_build_proxy_property_access_closure_try_build_proxy_property_access_closure_2(__args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<MaglevReducerLazyDeoptFrameScope<MaglevGraphBuilder>> as InvokeTryReduceArrayForEachClosure<MaglevGraphBuilderTryReduceArrayForEachClosure, Ptr<MaglevGraphBuilderTryReduceArrayForEachClosure>>: __invoke(ret: Self, __args: Ptr<MaglevGraphBuilderTryReduceArrayForEachClosure>, __args_2: JSFunctionRef, __args_3: Ptr<ValueNode>, __args_4: Ptr<ValueNode>, __args_5: Ptr<ValueNode>, __args_6: Ptr<ValueNode>, __args_7: Ptr<ValueNode>, __args_8: Ptr<ValueNode>) = __invoke_try_reduce_array_for_each_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MaglevReducerEagerDeoptFrameScope<MaglevGraphBuilder>> as InvokeTryReduceArrayForEachClosure<MaglevGraphBuilderTryReduceArrayForEachClosure_2, Ptr<MaglevGraphBuilderTryReduceArrayForEachClosure_2>>: __invoke(ret: Self, __args: Ptr<MaglevGraphBuilderTryReduceArrayForEachClosure_2>, __args_2: JSFunctionRef, __args_3: Ptr<ValueNode>, __args_4: Ptr<ValueNode>, __args_5: Ptr<ValueNode>, __args_6: Ptr<ValueNode>, __args_7: Ptr<ValueNode>, __args_8: Ptr<ValueNode>) = __invoke_try_reduce_array_for_each_closure_2);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_3> as InvokeHashEqHash<Ptr<ValueNode>, ReduceResult, Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_3>, Ptr<ValueNode>, (), (), (), (), (), (), (), (), (), (), (), ()>: __invoke(__args: Self, __args_2: Ptr<ValueNode>) -> ReduceResult = __invoke_try_reduce_array_map_closure_value_node_move);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_4> as InvokeGetArgumentValuesAsTupleClosure<Ptr<ValueNode>, Ptr<ValueNode>, ReduceResult, Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_4>, Ptr<ValueNode>, Ptr<ValueNode>, (), 0, 0, 0, 0, 0, 0>: __invoke(__args: Self, __args_2: Ptr<ValueNode>, __args_3: Ptr<ValueNode>) -> ReduceResult = __invoke_try_reduce_array_map_closure_try_reduce_array_map_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MaglevReducerLazyDeoptFrameScope<MaglevGraphBuilder>> as InvokeTryReduceArrayForEachClosure<MaglevGraphBuilderTryReduceArrayMapClosure, Ptr<MaglevGraphBuilderTryReduceArrayMapClosure>>: __invoke(ret: Self, __args: Ptr<MaglevGraphBuilderTryReduceArrayMapClosure>, __args_2: JSFunctionRef, __args_3: Ptr<ValueNode>, __args_4: Ptr<ValueNode>, __args_5: Ptr<ValueNode>, __args_6: Ptr<ValueNode>, __args_7: Ptr<ValueNode>, __args_8: Ptr<ValueNode>) = __invoke_try_reduce_array_map_closure_value_node);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MaglevReducerEagerDeoptFrameScope<MaglevGraphBuilder>> as InvokeTryReduceArrayForEachClosure<MaglevGraphBuilderTryReduceArrayMapClosure_2, Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_2>>: __invoke(ret: Self, __args: Ptr<MaglevGraphBuilderTryReduceArrayMapClosure_2>, __args_2: JSFunctionRef, __args_3: Ptr<ValueNode>, __args_4: Ptr<ValueNode>, __args_5: Ptr<ValueNode>, __args_6: Ptr<ValueNode>, __args_7: Ptr<ValueNode>, __args_8: Ptr<ValueNode>) = __invoke_try_reduce_array_map_closure_value_node_2);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult> for Ptr<TryWithArrayIterationArgsClosure<T, U>>
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        maglev_map_inference::KnownNodeAspects
            + EmitAbruptBlockEnd<DeoptimizeReason, Deopt, Ptr<DeoptimizeReason>>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToInt32>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiUntag>
            + AttachExtraInfoAndAddToGraph<CheckedSmiUntag>
            + AttachExtraInfoAndAddToGraph<Trap>
            + AttachExtraInfoAndAddToGraph<CheckMaglevType>
            + AttachExtraInfoAndAddToGraph<TruncateUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedIntPtrToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeInt32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeUint32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeIntPtrToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<Int32Add>
            + Select<T, U, MaglevReducerBuildInt32MaxClosure_3<T, U>>,
    FunctionRef<unsafe fn(usize) -> ReduceResult>: function_ref::New<MaglevReducerBuildInt32MaxClosure_2<T>, Ptr<MaglevReducerBuildInt32MaxClosure_2<T>>>
        + function_ref::New<MaglevReducerBuildInt32MaxClosure<T>, Ptr<MaglevReducerBuildInt32MaxClosure<T>>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_try_with_array_iteration_args_closure::<T, U>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy> functional::Invoke<ReduceResult> for Ptr<TryWithArrayIterationArgsClosure_2<T>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_try_with_array_iteration_args_closure_2::<T>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_4<T, U>>
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        maglev_map_inference::KnownNodeAspects
            + EmitAbruptBlockEnd<DeoptimizeReason, Deopt, Ptr<DeoptimizeReason>>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToInt32>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiUntag>
            + AttachExtraInfoAndAddToGraph<CheckedSmiUntag>
            + AttachExtraInfoAndAddToGraph<Trap>
            + AttachExtraInfoAndAddToGraph<CheckMaglevType>
            + AttachExtraInfoAndAddToGraph<TruncateUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedIntPtrToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeInt32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeUint32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeIntPtrToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<Int32Add>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_try_reduce_array_prototype_at_closure::<T, U>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_3<T>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_try_reduce_array_prototype_at_closure_2::<T>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_5<T, U>>
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        SelectTryReduceArrayPrototypeAtClosure<T, U, MaglevReducerTryReduceArrayPrototypeAtClosure_7<T, U>>,
    FunctionRef<unsafe fn(usize) -> ReduceResult>: function_ref::New<
            MaglevReducerTryReduceArrayPrototypeAtClosure<T, U>,
            Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure<T, U>>,
        > + function_ref::New<
            MaglevReducerTryReduceArrayPrototypeAtClosure_2<T, U>,
            Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_2<T, U>>,
        >,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult {
        __invoke_try_reduce_array_prototype_at_closure_3::<T, U>(__args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure<T, U>>
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        maglev_map_inference::KnownNodeAspects
            + EmitAbruptBlockEnd<AbortReason, Abort, Ptr<AbortReason>>
            + EmitAbruptBlockEnd<DeoptimizeReason, Deopt, Ptr<DeoptimizeReason>>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToInt32>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiUntag>
            + AttachExtraInfoAndAddToGraph<CheckedSmiUntag>
            + AttachExtraInfoAndAddToGraph<Trap>
            + AttachExtraInfoAndAddToGraph<CheckMaglevType>
            + AttachExtraInfoAndAddToGraph<TruncateUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedIntPtrToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeInt32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeUint32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeIntPtrToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<LoadHoleyFixedDoubleArrayElement>
            + AttachExtraInfoAndAddToGraph<LoadFixedDoubleArrayElement>
            + AttachExtraInfoAndAddToGraph<LoadTaggedField>
            + AttachExtraInfoAndAddToGraph<LoadFixedArrayElement>
            + AttachExtraInfoAndAddToGraph<ConvertHoleToUndefined>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult {
        __invoke_try_reduce_array_prototype_at_closure_4::<T, U>(__args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_2<T, U>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult {
        __invoke_try_reduce_array_prototype_at_closure_5::<T, U>(__args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerTryReduceArrayPrototypeAtClosure_6<T, U>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult {
        __invoke_try_reduce_array_prototype_at_closure_6::<T, U>(__args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerBuildInt32MaxClosure<T>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_build_int32_max_closure::<T>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerBuildInt32MaxClosure_2<T>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_build_int32_max_closure_2::<T>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerBuildInt32MinClosure<T>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_build_int32_min_closure::<T>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerBuildInt32MinClosure_2<T>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_build_int32_min_closure_2::<T>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerBuildInt32SignClosure_3<T, U>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_build_int32_sign_closure::<T, U>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerBuildInt32SignClosure_4<T, U>>
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        SelectBuildInt32SignClosure<T, U, MaglevReducerBuildInt32SignClosure_5<T, U>>,
    FunctionRef<unsafe fn(usize) -> ReduceResult>: function_ref::New<MaglevReducerBuildInt32SignClosure<T, U>, Ptr<MaglevReducerBuildInt32SignClosure<T, U>>>
        + function_ref::New<MaglevReducerBuildInt32SignClosure_2<T, U>, Ptr<MaglevReducerBuildInt32SignClosure_2<T, U>>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_build_int32_sign_closure_2::<T, U>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerBuildInt32SignClosure<T, U>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_build_int32_sign_closure_3::<T, U>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerBuildInt32SignClosure_2<T, U>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_build_int32_sign_closure_4::<T, U>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerBuildFloat64SignClosure_3<T, U>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_build_float64_sign_closure::<T, U>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerBuildFloat64SignClosure_4<T, U>>
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        SelectBuildFloat64SignClosure<T, U, MaglevReducerBuildFloat64SignClosure_5<T, U>>,
    FunctionRef<unsafe fn(usize) -> ReduceResult>: function_ref::New<MaglevReducerBuildFloat64SignClosure<T, U>, Ptr<MaglevReducerBuildFloat64SignClosure<T, U>>>
        + function_ref::New<MaglevReducerBuildFloat64SignClosure_2<T>, Ptr<MaglevReducerBuildFloat64SignClosure_2<T>>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_build_float64_sign_closure_2::<T, U>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerBuildFloat64SignClosure<T, U>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_build_float64_sign_closure_3::<T, U>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy> functional::Invoke<ReduceResult> for Ptr<MaglevReducerBuildFloat64SignClosure_2<T>> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult { __invoke_build_float64_sign_closure_4::<T>(__args) }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult>
    for Ptr<MaglevReducerTryReduceStringPrototypeCharAtClosure<T, U>>
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        maglev_map_inference::KnownNodeAspects
            + EmitAbruptBlockEnd<DeoptimizeReason, Deopt, Ptr<DeoptimizeReason>>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToInt32>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiUntag>
            + AttachExtraInfoAndAddToGraph<CheckedSmiUntag>
            + AttachExtraInfoAndAddToGraph<Trap>
            + AttachExtraInfoAndAddToGraph<CheckMaglevType>
            + AttachExtraInfoAndAddToGraph<TruncateUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedIntPtrToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeInt32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeUint32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeIntPtrToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<StringAt>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult {
        __invoke_try_reduce_string_prototype_char_at_closure::<T, U>(__args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult>
    for Ptr<MaglevReducerTryReduceStringPrototypeCharAtClosure_2<T, U>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult {
        __invoke_try_reduce_string_prototype_char_at_closure_2::<T, U>(__args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult>
    for Ptr<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<T, U>>
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        maglev_map_inference::KnownNodeAspects
            + EmitAbruptBlockEnd<DeoptimizeReason, Deopt, Ptr<DeoptimizeReason>>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToInt32>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiUntag>
            + AttachExtraInfoAndAddToGraph<CheckedSmiUntag>
            + AttachExtraInfoAndAddToGraph<Trap>
            + AttachExtraInfoAndAddToGraph<CheckMaglevType>
            + AttachExtraInfoAndAddToGraph<TruncateUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedIntPtrToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeInt32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeUint32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeIntPtrToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<BuiltinStringPrototypeCharCodeOrCodePointAt>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult {
        __invoke_try_reduce_string_prototype_char_code_at_closure::<T, U>(__args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult>
    for Ptr<MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<T, U>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult {
        __invoke_try_reduce_string_prototype_char_code_at_closure_2::<T, U>(__args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult>
    for Ptr<MaglevReducerTryReduceStringPrototypeCodePointAtClosure<T, U>>
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        maglev_map_inference::KnownNodeAspects
            + EmitAbruptBlockEnd<DeoptimizeReason, Deopt, Ptr<DeoptimizeReason>>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToInt32>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiUntag>
            + AttachExtraInfoAndAddToGraph<CheckedSmiUntag>
            + AttachExtraInfoAndAddToGraph<Trap>
            + AttachExtraInfoAndAddToGraph<CheckMaglevType>
            + AttachExtraInfoAndAddToGraph<TruncateUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedIntPtrToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeInt32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeUint32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeIntPtrToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<BuiltinStringPrototypeCharCodeOrCodePointAt>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult {
        __invoke_try_reduce_string_prototype_code_point_at_closure::<T, U>(__args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult>
    for Ptr<MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<T, U>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult {
        __invoke_try_reduce_string_prototype_code_point_at_closure_2::<T, U>(__args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<Ptr<RootConstant>>
    for Ptr<MaglevReducerTryReduceStringPrototypeSliceClosure<T, U>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> Ptr<RootConstant> {
        __invoke_try_reduce_string_prototype_slice_closure::<T, U>(__args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> functional::Invoke<ReduceResult>
    for Ptr<MaglevReducerTryReduceStringPrototypeSliceClosure_2<T, U>>
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        maglev_map_inference::KnownNodeAspects
            + EmitAbruptBlockEnd<DeoptimizeReason, Deopt, Ptr<DeoptimizeReason>>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagInt32>
            + AttachExtraInfoAndAddToGraph<Int32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagUint32>
            + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagFloat64>
            + AttachExtraInfoAndAddToGraph<Float64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiTagIntPtr>
            + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToInt32>
            + AttachExtraInfoAndAddToGraph<UnsafeSmiUntag>
            + AttachExtraInfoAndAddToGraph<CheckedSmiUntag>
            + AttachExtraInfoAndAddToGraph<Trap>
            + AttachExtraInfoAndAddToGraph<CheckMaglevType>
            + AttachExtraInfoAndAddToGraph<TruncateUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedUint32ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedIntPtrToInt32>
            + AttachExtraInfoAndAddToGraph<CheckedNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeInt32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeUint32ToFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeIntPtrToFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeHoleyFloat64ToFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<ChangeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<UnsafeFloat64ToHoleyFloat64>
            + AttachExtraInfoAndAddToGraph<Int32Subtract>
            + AttachExtraInfoAndAddToGraph<StringAt>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> ReduceResult {
        __invoke_try_reduce_string_prototype_slice_closure_2::<T, U>(__args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Ptr<BackingStoreTryAllocateAndPartiallyCommitMemoryClosure> as functional::Invoke<bool>: __invoke(__args: Self) -> bool = __invoke_try_allocate_and_partially_commit_memory_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2> as functional::Invoke<bool>: __invoke(__args: Self) -> bool = __invoke_try_allocate_and_partially_commit_memory_closure_2);

#[cfg(feature = "v8")]
impl<T: Copy> InvokeGetBufferSizeAndAlignmentForClosure<usize, i32> for Ptr<GetBufferSizeAndAlignmentForClosure<T>>
where
    GetBufferSizeAndAlignmentForClosure<T>: CallWithIndex,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: usize, __args_3: i32) {
        __invoke_get_buffer_size_and_alignment_for_closure::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<ArbitraryFloat32Closure_2> as InvokeHashEqHash<Float32, OptionalU32Tuple, Ptr<ArbitraryFloat32Closure_2>, Ptr<Float32>, (), (), (), (), (), (), (), (), (), (), (), ()>: __invoke(__args: Self, __args_2: Float32) -> OptionalU32Tuple = __invoke_arbitrary_float32_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ArbitrarySimdClosure_2> as InvokeHashEqHash<Simd128, OptionalI32Array, Ptr<ArbitrarySimdClosure_2>, Ptr<Simd128>, (), (), (), (), (), (), (), (), (), (), (), ()>: __invoke(__args: Self, __args_2: Simd128) -> OptionalI32Array = __invoke_arbitrary_simd_closure);

#[cfg(feature = "unittests")]
impl<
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
    T2_9: Copy,
>
    InvokeHashEqHash<
        Ptr<FuzzTest>,
        unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>>,
        Ptr<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>,
        Ptr<FuzzTest>,
        X,
        Y,
        Z,
        T2,
        T2_2,
        T2_3,
        T2_4,
        T2_5,
        T2_6,
        T2_7,
        T2_8,
        T2_9,
    > for Ptr<GetFuzzTestFuzzerFactoryClosure<T, U, V, W>>
where
    GetFuzzTestFuzzerFactoryClosure<T, U, V, W>:
        CallWithTest<X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7, T2_8, T2_9>,
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: Ptr<FuzzTest>,
    ) -> unique_ptr<FuzzTestFuzzer, default_delete<FuzzTestFuzzer>> {
        __invoke_get_fuzz_test_fuzzer_factory_closure::<
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
            T2_7,
            T2_8,
            T2_9,
        >(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<RuntimeClosure> as InvokeGetBufferSizeAndAlignmentForClosure<string_view, Span<string>>: __invoke(__args: Self, __args_2: string_view, __args_3: Span<string>) = __invoke_runtime_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<AnyInvocable_2> as InvokeGetBufferSizeAndAlignmentForClosure<string_view, Span<string>>: __invoke(__args: Self, __args_2: string_view, __args_3: Span<string>) = __invoke_fn_any_invocable);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MaglevGraphBuilderClosure> as functional::Invoke<ReduceResult>: __invoke(__args: Self) -> ReduceResult = __invoke_maglev_graph_builder_closure);
#[cfg(feature = "v8")]
rt::forward!(Ptr<MaglevGraphBuilderClosure_2> as functional::Invoke<ReduceResult>: __invoke(__args: Self) -> ReduceResult = __invoke_maglev_graph_builder_closure_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ImplBernoulli> as InvokeResolveAllClosure<f64, bool, Ptr<ImplBernoulli>, Ptr<f64>, (), 0, 0, 0>: __invoke(__args: Self, __args_2: f64) -> bool = __invoke_impl_bernoulli);

#[cfg(feature = "unittests")]
impl<T: Copy> InvokeGetArgumentValuesAsTupleClosure<T, T, T, Ptr<ImplBeta<T>>, Ptr<T>, Ptr<T>, (), 0, 0, 0, 0, 0, 0>
    for Ptr<ImplBeta<T>>
where
    ImplBeta<T>: CallWithF64<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: T) -> T {
        __invoke_impl_beta::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> InvokeResolveAllClosure<T, T, Ptr<ImplExponential<T>>, Ptr<T>, (), 0, 0, 0> for Ptr<ImplExponential<T>>
where
    ImplExponential<T>: CallWithLambda_2<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T) -> T { __invoke_impl_exponential::<T>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> InvokeGetArgumentValuesAsTupleClosure<T, T, T, Ptr<ImplGaussian<T>>, Ptr<T>, Ptr<T>, (), 0, 0, 0, 0, 0, 0>
    for Ptr<ImplGaussian<T>>
where
    ImplGaussian<T>: CallWithMean<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: T) -> T {
        __invoke_impl_gaussian::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> InvokeI8<T, T, T, Ptr<ImplLogUniform<T>>, Ptr<T>, Ptr<T>> for Ptr<ImplLogUniform<T>>
where
    ImplLogUniform<T>: CallWithI8<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: T, __args_4: T) -> T {
        __invoke_impl_log_uniform::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> InvokeResolveAllClosure<f64, T, Ptr<ImplPoisson<T>>, Ptr<f64>, (), 0, 0, 0> for Ptr<ImplPoisson<T>>
where
    ImplPoisson<T>: CallWithLambda<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: f64) -> T { __invoke_impl_poisson::<T>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy> InvokeI8<U, T, T, Ptr<ImplUniform<T>>, Ptr<U>, Ptr<T>> for Ptr<ImplUniform<T>>
where
    ImplUniform<T>: register_absl_fuzzing_mocks::Call<U, T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: U, __args_3: T, __args_4: T) -> T {
        __invoke_impl_uniform_ref::<T, U>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> InvokeGetArgumentValuesAsTupleClosure<T, T, T, Ptr<ImplUniform<T>>, Ptr<T>, Ptr<T>, (), 0, 0, 0, 0, 0, 0>
    for Ptr<ImplUniform<T>>
where
    ImplUniform<T>: register_absl_fuzzing_mocks::Call<IntervalClosedOpenTag, T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: T) -> T {
        __invoke_impl_uniform_impl_uniform::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> InvokeHashNodeClosure<T, Ptr<ImplUniform<T>>, 0, (), ()> for Ptr<ImplUniform<T>>
where
    ImplUniform<T>: Call<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> T { __invoke_impl_uniform::<T>(__args) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> InvokeI8<T, f64, T, Ptr<ImplZipf<T>>, Ptr<T>, Ptr<f64>> for Ptr<ImplZipf<T>>
where
    ImplZipf<T>: CallWithI8AndValue<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: f64, __args_4: f64) -> T {
        __invoke_impl_zipf::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<__bind_front_t<Ptr<FuzzTestFuzzerImpl>>> as InvokePrintCorpusValueClosure<string_view, optional_2<i32>, Ptr<FuzzTestFuzzerImplInput>, FuzzTestFuzzerImplInput>: __invoke(__args: Self, __args_2: string_view, __args_3: optional_2<i32>, __args_4: Ptr<FuzzTestFuzzerImplInput>) = __invoke_member_bind_front_t_ref);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<__bind_front_t<Ptr<RuntimeWatchdog>>> as thread::Invoke: __invoke(__args: Self) = crate::test_::unittests::copies::lib::type_traits::__invoke_member_bind_front_t);

impl<T: Copy, U: Copy, V: Copy, W: Copy> InvokeEqualTo<T, U, Ptr<__equal_to>, Ptr<V>, Ptr<W>> for __equal_to
where
    Self: algorithm::CallWithValue<T, U, V, W>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U) -> bool {
        __invoke_equal_to::<T, U, V, W>(__args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy>
    InvokeHashEqHash<Ptr<T>, Ptr<T>, Ptr<__identity>, U, (), (), (), (), (), (), (), (), (), (), (), ()>
    for __identity
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) -> Ptr<T> { __invoke_identity::<T>(__args, __args_2) }
}

impl<T: Copy, U: Copy> InvokeGetArgumentValuesAsTupleClosure<T, T, bool, Ptr<LessVoid>, U, Ptr<T>, (), 0, 0, 0, 0, 0, 0>
    for LessVoid
where
    Self: CallWithLhs<T, T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: T) -> bool {
        __invoke_void::<T>(__args, __args_2, __args_3)
    }
}

impl<U: Copy, const N: usize, T: Copy>
    InvokeResolveAllClosure<U, array<i8, N>, Option<unsafe fn(T) -> array<i8, N>>, Ptr<U>, (), 0, 0, 0>
    for Option<unsafe fn(T) -> array<i8, N>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: U) -> array<i8, N> { __invoke_fn::<T, N, U>(__args, __args_2) }
}

impl<T: Copy, U: Copy> InvokeHashNodeClosure<T, U, 0, (), ()> for Option<unsafe fn() -> T> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> T { __invoke_4::<T>(__args) }
}

impl<W: Copy, X: Copy, V: Copy, T: Copy, U: Copy, Y: Copy, T_2: Copy, U_2: Copy>
    InvokeGetArgumentValuesAsTupleClosure<W, X, V, T, U, Y, (), 0, 0, 0, 0, 0, 0> for Option<unsafe fn(T_2, U_2) -> V>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: W, __args_3: X) -> V {
        __invoke_3::<T_2, U_2, V, W, X>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(Ptr<function_3<TNode<Name>>> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<Name>: __invoke(__args: Self) -> TNode<Name> = crate::src::builtins::copies::lib::type_traits::__invoke_fn);
#[cfg(feature = "benchmarks")]
rt::forward!(Ptr<function<*const __policy_storage, i32>> as InvokeHandleReplacementFieldClosure<i32, function<*const __policy_storage, i32>, i32, ()>: __invoke(__args: Self, __args_2: i32) = crate::test_::benchmarks::cpp::copies::lib::type_traits::__invoke_fn);

impl<T: Copy> InvokeHashEqHash<Ptr<T>, Ptr<T>, Ptr<identity>, Ptr<T>, (), (), (), (), (), (), (), (), (), (), (), ()>
    for identity
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) -> Ptr<T> { __invoke_identity_2::<T>(__args, __args_2) }
}

impl<_Args1: Copy> InvokeFn<_Args1, _Args1, _Args1, Ptr<plus<_Args1>>, _Args1, _Args1, 0> for plus<_Args1>
where
    Self: CallWithU32<_Args1>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args1) -> _Args1 {
        __invoke_plus::<_Args1>(__args, __args_2, __args_3)
    }
}

impl<T: Copy, _Args1: Copy, _Args2: Copy>
    InvokeGetArgumentValuesAsTupleClosure<T, T, bool, Ptr<RangesLess>, _Args1, _Args2, (), 0, 0, 0, 0, 0, 0>
    for RangesLess
where
    Self: CallWithI32AndValue<T, _Args1, _Args2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: T) -> bool {
        __invoke_less::<_Args1, _Args2, T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl<_Args2: Copy, U: Copy, T: Copy>
    InvokeFn<Ptr<Ptr<Isolate>>, Ptr<_Args2>, U, Ptr<ActionIgnoreArgs<ReturnActionImpl<T, U>>>, Ptr<Isolate>, _Args2, 0>
    for Ptr<ActionIgnoreArgs<ReturnActionImpl<T, U>>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<Ptr<Isolate>>, __args_3: Ptr<_Args2>) -> U {
        __invoke_impl::<_Args2, T, U>(__args, __args_2, __args_3)
    }
}

impl<U: Copy, V: Copy, T: Copy, W: Copy> InvokeTestBodyClosure<Ptr<U>, V, Ptr<StdFunctionAdaptor<T>>, Ptr<W>, 0>
    for StdFunctionAdaptor<T>
where
    Self: CallWithArgs<U, V, Ptr<W>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<U>) -> V {
        __invoke_std_function_adaptor_ptr::<T, U, V, W>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<OnceImpl<i32, usize>> as InvokeHashNodeClosure<usize, Ptr<StdFunctionAdaptor<OnceImpl<i32, usize>>>, 0, (), ()>: __invoke(__args: Self) -> usize = __invoke_usize_once_impl);

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, T: Copy, _Args2: Copy>
    InvokeFn<Ptr<U>, V, W, Ptr<StdFunctionAdaptor<T>>, Ptr<Isolate>, _Args2, 0> for StdFunctionAdaptor<T>
where
    Self: CallWith2Args<U, V, W, _Args2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<U>, __args_3: V) -> W {
        __invoke_std_function_adaptor_isolate::<_Args2, T, U, V, W>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure> as Invoke<Ptr<StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>>: __invoke(__args: Self) = __invoke_test_body_closure_std_function_adaptor);
#[cfg(feature = "unittests")]
rt::forward!(ReturnActionImpl<i32, usize> as InvokeHashNodeClosure<usize, Ptr<ReturnActionImpl<i32, usize>>, 0, (), ()>: __invoke(__args: Self) -> usize = __invoke_usize_impl);
#[cfg(feature = "testing")]
rt::forward!(Ptr<TestPropertyKeyIs> as InvokeCompactMicrotaskQueuesClosure<TestProperty, Ptr<TestProperty>>: __invoke(__args: Self, __args_2: Ptr<TestProperty>) -> bool = __invoke_test_property_key_is);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> InvokeTestBodyClosure<Ptr<T>, U, Ptr<ActionAdaptor<function_2<*mut T, U>>>, Ptr<T>, 0>
    for ActionAdaptor<function_2<*mut T, U>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) -> U { __invoke_action_adaptor_ptr::<T, U>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
rt::forward!(ActionAdaptor<function_3<usize>> as InvokeHashNodeClosure<usize, Ptr<ActionAdaptor<function_3<usize>>>, 0, (), ()>: __invoke(__args: Self) -> usize = __invoke_action_adaptor);

#[cfg(feature = "unittests")]
impl<_Args2: Copy, U: Copy, T: Copy>
    InvokeFn<Ptr<Isolate>, _Args2, U, Ptr<ActionAdaptor<function_4<*mut Isolate, T, U>>>, Ptr<Isolate>, _Args2, 0>
    for ActionAdaptor<function_4<*mut Isolate, T, U>>
where
    OnceAction<function_4<*mut Isolate, T, U>>: gmock_spec_builders::Call<_Args2, U>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<Isolate>, __args_3: _Args2) -> U {
        __invoke_action_adaptor_isolate::<_Args2, T, U>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ActionAdaptor<function_6> as Invoke<Ptr<ActionAdaptor<function_6>>>: __invoke(__args: Self) = __invoke_action_adaptor_2);

#[cfg(feature = "v8")]
impl
    InvokeGetArgumentValuesAsTupleClosure<
        Ptr<LiveRange>,
        Ptr<LiveRange>,
        bool,
        Ptr<LiveRangeOrdering>,
        Ptr<Ptr<LiveRange>>,
        Ptr<Ptr<LiveRange>>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
    > for LiveRangeOrdering
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<LiveRange>, __args_3: Ptr<LiveRange>) -> bool {
        __invoke_live_range_ordering(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(LiveRangeOrdering as InvokeGetArgumentValuesAsTupleClosure<Ptr<TopLevelLiveRange>, Ptr<TopLevelLiveRange>, bool, Ptr<LiveRangeOrdering>, Ptr<Ptr<TopLevelLiveRange>>, Ptr<Ptr<TopLevelLiveRange>>, (), 0, 0, 0, 0, 0, 0>: __invoke(__args: Self, __args_2: Ptr<TopLevelLiveRange>, __args_3: Ptr<TopLevelLiveRange>) -> bool = crate::src::copies::lib::type_traits::__invoke_live_range_ordering);
#[cfg(feature = "v8")]
rt::forward!(Ptr<WasmRevecAnalyzerClosure> as InvokeAllOfClosure<Ptr<WasmMemory>, Ptr<WasmMemory>>: __invoke(__args: Self, __args_2: Ptr<WasmMemory>) -> bool = __invoke_wasm_revec_analyzer_closure);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Closure> as InvokeTestBodyClosure<Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, bool, Ptr<Closure>, Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, 0>: __invoke(__args: Self, __args_2: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>) -> bool = crate::test_::unittests::copies::lib::type_traits::__invoke_closure);
#[cfg(feature = "v8")]
rt::forward!(EntryPositionLess as InvokeEqualTo<Ptr<DebugSideTableEntry>, Ptr<DebugSideTableEntry>, Ptr<EntryPositionLess>, Ptr<DebugSideTableEntry>, Ptr<DebugSideTableEntry>>: __invoke(__args: Self, __args_2: Ptr<DebugSideTableEntry>, __args_3: Ptr<DebugSideTableEntry>) -> bool = __invoke_entry_position_less);

#[cfg(feature = "v8")]
impl<T: Copy> InvokeU8<pair<span<u8>, T>, pair<span<u8>, T>, Ptr<pair<span<u8>, T>>, Ptr<pair<span<u8>, T>>>
    for Ptr<FirstLessThan<T>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<pair<span<u8>, T>>, __args_3: Ptr<pair<span<u8>, T>>) -> bool {
        __invoke_first_less_than::<T>(__args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy> InvokeHandleReplacementFieldClosure<Ptr<T>, Ptr<Option<unsafe fn(*mut T)>>, Ptr<U>, ()>
    for Option<unsafe fn(*mut T)>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) { __invoke_fn_ref::<T>(__args, __args_2) }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut Heap, usize, usize, bool)> as InvokeGenerateAsyncFromSyncIteratorPrototypeReturnImplClosure<Ptr<Heap>, usize, usize, bool, Ptr<Option<unsafe fn(*mut Heap, usize, usize, bool)>>>: __invoke(__args: Self, __args_2: Ptr<Heap>, __args_3: usize, __args_4: usize, __args_5: bool) = __invoke_fn_bool);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)> as InvokeForEachOperandClosureWith5Args<Ptr<MaglevAssembler>, ObjectConversion, Register, Register, Ptr<ToNumberOrNumeric>, ZoneLabelRef, Ptr<Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>>, Ptr<MaglevAssembler>, ObjectConversion, Register, Register, Ptr<ToNumberOrNumeric>, ZoneLabelRef, 0, 0, 0, 0, 0, 0, 0, 0, 0>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: ObjectConversion, __args_4: Register, __args_5: Register, __args_6: Ptr<ToNumberOrNumeric>, __args_7: ZoneLabelRef) = __invoke_fn_object_conversion);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize)> as InvokeFn2Registers<Register, Register, Ptr<StoreContextSlotWithWriteBarrier>, ZoneLabelRef, Ptr<Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize)>>>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: Register, __args_4: Register, __args_5: Register, __args_6: Register, __args_7: Ptr<StoreContextSlotWithWriteBarrier>, __args_8: ZoneLabelRef, __args_9: ZoneLabelRef) = __invoke_fn_fn_register);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)> as InvokeForEachOperandClosureWith5Args<Ptr<MaglevAssembler>, Register, Register, Register, RegisterSnapshot, ZoneLabelRef, Ptr<Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>>, Ptr<MaglevAssembler>, Register, Register, Register, RegisterSnapshot, ZoneLabelRef, 0, 0, 0, 0, 0, 0, 0, 0, 0>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: Register, __args_4: Register, __args_5: Register, __args_6: RegisterSnapshot, __args_7: ZoneLabelRef) = __invoke_fn_register_maglev_assembler);

#[cfg(feature = "v8")]
impl<_Args2: Copy, _Args5: Copy, V: Copy, T: Copy, U: Copy>
    InvokeForEachOperandClosureWith5Args<
        Ptr<MaglevAssembler>,
        _Args2,
        Register,
        Register,
        _Args5,
        Ptr<V>,
        Ptr<Option<unsafe fn(*mut MaglevAssembler, T, u8, u8, U, *mut V)>>,
        Ptr<MaglevAssembler>,
        _Args2,
        Register,
        Register,
        _Args5,
        Ptr<V>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    > for Option<unsafe fn(*mut MaglevAssembler, T, u8, u8, U, *mut V)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: Ptr<MaglevAssembler>,
        __args_3: _Args2,
        __args_4: Register,
        __args_5: Register,
        __args_6: _Args5,
        __args_7: Ptr<V>,
    ) {
        __invoke_fn_ref_3::<_Args2, _Args5, T, U, V>(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)> as InvokeFnRegister<Register, Register, Ptr<LoadContextSlot>, ZoneLabelRef, Ptr<Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>>>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: Register, __args_4: Register, __args_5: Ptr<LoadContextSlot>, __args_6: ZoneLabelRef) = __invoke_fn_register_register);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)> as InvokeFn2Registers<RegisterSnapshot, MapRef, bool, optional_3<Register>, Ptr<Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>>>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: Register, __args_4: Register, __args_5: RegisterSnapshot, __args_6: MapRef, __args_7: bool, __args_8: ZoneLabelRef, __args_9: optional_3<Register>) = __invoke_fn_fn_register_snapshot);

#[cfg(feature = "v8")]
impl<_Args2: Copy, _Args4: Copy, V: Copy, T: Copy, U: Copy>
    InvokeFnRegister<_Args2, Register, _Args4, Ptr<V>, Ptr<Option<unsafe fn(*mut MaglevAssembler, T, u8, U, *mut V)>>>
    for Option<unsafe fn(*mut MaglevAssembler, T, u8, U, *mut V)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: Ptr<MaglevAssembler>,
        __args_3: _Args2,
        __args_4: Register,
        __args_5: _Args4,
        __args_6: Ptr<V>,
    ) {
        __invoke_fn_ref_ptr::<_Args2, _Args4, T, U, V>(__args, __args_2, __args_3, __args_4, __args_5, __args_6)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeFnRegister<
        T,
        Register,
        ZoneLabelRef,
        ZoneLabelRef,
        Ptr<Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>>,
    > for Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: Ptr<MaglevAssembler>,
        __args_3: T,
        __args_4: Register,
        __args_5: ZoneLabelRef,
        __args_6: ZoneLabelRef,
    ) {
        __invoke_fn_ref_zone_label_ref::<T, Register, ZoneLabelRef, usize>(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize)> as InvokeFnRegister<XMMRegister, XMMRegister, XMMRegister, ZoneLabelRef, Ptr<Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize)>>>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: XMMRegister, __args_4: XMMRegister, __args_5: XMMRegister, __args_6: ZoneLabelRef) = __invoke_fn_ref_zone_label_ref::<XMMRegister, XMMRegister, XMMRegister, u8>);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, usize)> as crate::lib::tuple::InvokeFn<Register, ZoneLabelRef, Ptr<Option<unsafe fn(*mut MaglevAssembler, u8, usize)>>>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: Register, __args_4: ZoneLabelRef) = __invoke_fn_zone_label_ref);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    InvokeFnWithArgs<T, U, ZoneLabelRef, Ptr<Option<unsafe fn(*mut MaglevAssembler, u8, V, usize)>>>
    for Option<unsafe fn(*mut MaglevAssembler, u8, V, usize)>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: T, __args_4: U, __args_5: ZoneLabelRef) {
        __invoke_fn_ref_fn::<T, U, ZoneLabelRef, u8, V, usize>(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)> as InvokeFnWithArgs<ZoneLabelRef, ZoneLabelRef, Register, Ptr<Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>>>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: ZoneLabelRef, __args_4: ZoneLabelRef, __args_5: Register) = __invoke_fn_ref_fn::<ZoneLabelRef, ZoneLabelRef, Register, usize, usize, u8>);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)> as InvokeForEachOperandClosureWith6Args<Ptr<MaglevAssembler>, BuiltinStringPrototypeCharCodeOrCodePointAtMode, RegisterSnapshot, ZoneLabelRef, Register, Register, Register, Ptr<Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>>, Ptr<MaglevAssembler>, BuiltinStringPrototypeCharCodeOrCodePointAtMode, RegisterSnapshot, ZoneLabelRef, Register, Register, Register, 0, 0, 0, 0, 0, 0, 0, 0>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: BuiltinStringPrototypeCharCodeOrCodePointAtMode, __args_4: RegisterSnapshot, __args_5: ZoneLabelRef, __args_6: Register, __args_7: Register, __args_8: Register) = __invoke_fn_maglev_assembler_zone_label_ref);

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeForEachOperandClosureWithArgs<
        Ptr<MaglevAssembler>,
        Ptr<T>,
        Ptr<Option<unsafe fn(*mut MaglevAssembler, *mut T)>>,
        Ptr<MaglevAssembler>,
        Ptr<T>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for Option<unsafe fn(*mut MaglevAssembler, *mut T)>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: Ptr<T>) {
        __invoke_fn_ref_move::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)> as InvokeFnWithArgs<Ptr<CheckValueEqualsString>, ZoneLabelRef, DeoptimizeReason, Ptr<Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>>>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: Ptr<CheckValueEqualsString>, __args_4: ZoneLabelRef, __args_5: DeoptimizeReason) = __invoke_fn_deoptimize_reason);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)> as InvokeForEachOperandClosureWith5Args<Ptr<MaglevAssembler>, RegisterSnapshot, Register, Builtin, i32, ZoneLabelRef, Ptr<Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>>, Ptr<MaglevAssembler>, RegisterSnapshot, Register, Builtin, i32, ZoneLabelRef, 0, 0, 0, 0, 0, 0, 0, 0, 0>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: RegisterSnapshot, __args_4: Register, __args_5: Builtin, __args_6: i32, __args_7: ZoneLabelRef) = __invoke_fn_register_snapshot_zone_label_ref);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)> as InvokeForEachOperandClosureWith5Args<Ptr<MaglevAssembler>, RegisterSnapshot, Register, Builtin, Register, ZoneLabelRef, Ptr<Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>>, Ptr<MaglevAssembler>, RegisterSnapshot, Register, Builtin, Register, ZoneLabelRef, 0, 0, 0, 0, 0, 0, 0, 0, 0>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: RegisterSnapshot, __args_4: Register, __args_5: Builtin, __args_6: Register, __args_7: ZoneLabelRef) = __invoke_fn_register_snapshot_zone_label_ref_2);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)> as InvokeForEachOperandClosureWith5Args<Ptr<MaglevAssembler>, RegisterSnapshot, ZoneLabelRef, Register, Register, Register, Ptr<Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>>, Ptr<MaglevAssembler>, RegisterSnapshot, ZoneLabelRef, Register, Register, Register, 0, 0, 0, 0, 0, 0, 0, 0, 0>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: RegisterSnapshot, __args_4: ZoneLabelRef, __args_5: Register, __args_6: Register, __args_7: Register) = __invoke_fn_register_snapshot_register);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)> as InvokeForEachOperandClosureWith5Args<Ptr<MaglevAssembler>, RegisterSnapshot, ZoneLabelRef, Register, Register, Ptr<MigrateMapIfNeeded>, Ptr<Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>>, Ptr<MaglevAssembler>, RegisterSnapshot, ZoneLabelRef, Register, Register, Ptr<MigrateMapIfNeeded>, 0, 0, 0, 0, 0, 0, 0, 0, 0>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: RegisterSnapshot, __args_4: ZoneLabelRef, __args_5: Register, __args_6: Register, __args_7: Ptr<MigrateMapIfNeeded>) = __invoke_fn_register_snapshot_migrate_map_if_needed);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)> as InvokeForEachOperandClosureWith6Args<Ptr<MaglevAssembler>, ZoneLabelRef, Register, i32, Register, RegisterSnapshot, TrustedPointerTag, Ptr<Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>>, Ptr<MaglevAssembler>, ZoneLabelRef, Register, i32, Register, RegisterSnapshot, TrustedPointerTag, 0, 0, 0, 0, 0, 0, 0, 0>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: ZoneLabelRef, __args_4: Register, __args_5: i32, __args_6: Register, __args_7: RegisterSnapshot, __args_8: TrustedPointerTag) = __invoke_fn_maglev_assembler_i32);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)> as InvokeForEachOperandClosureWith6Args<Ptr<MaglevAssembler>, ZoneLabelRef, Register, i32, Register, RegisterSnapshot, ValueIsCompressed, Ptr<Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>>, Ptr<MaglevAssembler>, ZoneLabelRef, Register, i32, Register, RegisterSnapshot, ValueIsCompressed, 0, 0, 0, 0, 0, 0, 0, 0>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: ZoneLabelRef, __args_4: Register, __args_5: i32, __args_6: Register, __args_7: RegisterSnapshot, __args_8: ValueIsCompressed) = __invoke_fn_maglev_assembler_i32_2);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)> as InvokeForEachOperandClosureWith6Args<Ptr<MaglevAssembler>, ZoneLabelRef, Register, Register, Register, RegisterSnapshot, ValueIsCompressed, Ptr<Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>>, Ptr<MaglevAssembler>, ZoneLabelRef, Register, Register, Register, RegisterSnapshot, ValueIsCompressed, 0, 0, 0, 0, 0, 0, 0, 0>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: ZoneLabelRef, __args_4: Register, __args_5: Register, __args_6: Register, __args_7: RegisterSnapshot, __args_8: ValueIsCompressed) = __invoke_fn_maglev_assembler_register);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)> as InvokeFnRegister<ZoneLabelRef, Register, Register, RegisterSnapshot, Ptr<Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>>>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: ZoneLabelRef, __args_4: Register, __args_5: Register, __args_6: RegisterSnapshot) = __invoke_fn_register_zone_label_ref);

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeFnWithArgs<ZoneLabelRef, Register, Ptr<T>, Ptr<Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut T)>>>
    for Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut T)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: Ptr<MaglevAssembler>,
        __args_3: ZoneLabelRef,
        __args_4: Register,
        __args_5: Ptr<T>,
    ) {
        __invoke_fn_ref_fn_zone_label_ref::<T>(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)> as InvokeFnRegister<ZoneLabelRef, Ptr<CheckedInternalizedString>, Register, Register, Ptr<Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>>>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: ZoneLabelRef, __args_4: Ptr<CheckedInternalizedString>, __args_5: Register, __args_6: Register) = __invoke_fn_checked_internalized_string);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)> as InvokeFnRegister<ZoneLabelRef, Ptr<FunctionEntryStackCheck>, Builtin, i32, Ptr<Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>>>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: ZoneLabelRef, __args_4: Ptr<FunctionEntryStackCheck>, __args_5: Builtin, __args_6: i32) = __invoke_fn_function_entry_stack_check);

#[cfg(feature = "v8")]
impl<T: Copy, _Args6: Copy, U: Copy>
    InvokeForEachOperandClosureWith5Args<
        Ptr<MaglevAssembler>,
        ZoneLabelRef,
        Ptr<T>,
        Register,
        Register,
        _Args6,
        Ptr<Option<unsafe fn(*mut MaglevAssembler, usize, *mut T, u8, u8, U)>>,
        Ptr<MaglevAssembler>,
        ZoneLabelRef,
        Ptr<T>,
        Register,
        Register,
        _Args6,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    > for Option<unsafe fn(*mut MaglevAssembler, usize, *mut T, u8, u8, U)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: Ptr<MaglevAssembler>,
        __args_3: ZoneLabelRef,
        __args_4: Ptr<T>,
        __args_5: Register,
        __args_6: Register,
        __args_7: _Args6,
    ) {
        __invoke_fn_ref_register::<_Args6, T, U>(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)> as crate::lib::tuple::InvokeFn<ZoneLabelRef, Ptr<Node>, Ptr<Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>>>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: ZoneLabelRef, __args_4: Ptr<Node>) = __invoke_fn_node);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)> as InvokeFnWithArgs<ZoneLabelRef, Ptr<Node>, ReduceInterruptBudgetType, Ptr<Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>>>: __invoke(__args: Self, __args_2: Ptr<MaglevAssembler>, __args_3: ZoneLabelRef, __args_4: Ptr<Node>, __args_5: ReduceInterruptBudgetType) = __invoke_fn_reduce_interrupt_budget_type);
#[cfg(feature = "torque_base")]
rt::forward!(Option<unsafe fn(*mut JsonValue)> as InvokeHandleReplacementFieldClosure<Ptr<JsonValue>, Ptr<Option<unsafe fn(*mut JsonValue)>>, JsonValue, ()>: __invoke(__args: Self, __args_2: Ptr<JsonValue>) = crate::src::torque::copies::lib::type_traits::__invoke_fn);

impl<T: Copy, U: Copy> InvokeHandleReplacementFieldClosure<Ptr<T>, U, Ptr<T>, ()> for Ptr<rt::MemberFn> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Ptr<T>) { __invoke_ptr::<T>(__args, __args_2) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper<_Ret> {
    pub _empty: u8,
    pub _of: PhantomData<_Ret>,
}

#[cfg(feature = "builtins")]
pub type InvokeVoidReturnWrapperJSFunction = __invoke_void_return_wrapper<pair<TNode<JSFunction>, TNode<JSFunction>>>;

impl<_Ret: Copy> __invoke_void_return_wrapper<_Ret> {
    #[inline]
    pub unsafe fn __call_3<_Args1: Copy, T: Copy, U: Copy, V: Copy, const N: i32>(__args: T, __args_2: U) -> _Ret
    where
        T: InvokeTestBodyClosure<U, _Ret, Ptr<V>, _Args1, N>,
    {
        <T as InvokeTestBodyClosure<U, _Ret, Ptr<V>, _Args1, N>>::__invoke(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_ref<T: Copy, U: Copy, V: Copy, W: Copy>(__args: T) -> _Ret
    where
        T: InvokeHashNodeClosure<_Ret, Ptr<U>, 0, V, W>,
    {
        <T as InvokeHashNodeClosure<_Ret, Ptr<U>, 0, V, W>>::__invoke(__args)
    }

    #[inline]
    pub unsafe fn __call_2<_Args1: Copy, _Args2: Copy, _Args3: Copy, T: Copy>(
        __args: Ptr<T>,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: _Args3,
    ) -> _Ret
    where
        Ptr<T>: InvokeAnalyzeClosure<_Args1, _Args2, _Args3, _Ret, _Args1, _Args2, _Args3>,
    {
        <Ptr<T> as InvokeAnalyzeClosure<_Args1, _Args2, _Args3, _Ret, _Args1, _Args2, _Args3>>::__invoke(
            __args, __args_2, __args_3, __args_4,
        )
    }

    #[inline]
    pub unsafe fn __call_ref_6<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, const N: i32>(
        __args: T,
        __args_2: U,
        __args_3: V,
    ) -> _Ret
    where
        T: InvokeFn<U, V, _Ret, Ptr<W>, _Args1, _Args2, N>,
    {
        <T as InvokeFn<U, V, _Ret, Ptr<W>, _Args1, _Args2, N>>::__invoke(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_move<_Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(__args: T, __args_2: _Args1) -> _Ret
    where
        _Ret: New<U, V>,
        T: InvokeTestBodyClosure<_Args1, U, Ptr<W>, _Args1, 0>,
    {
        <_Ret as New<U, V>>::new(<T as InvokeTestBodyClosure<_Args1, U, Ptr<W>, _Args1, 0>>::__invoke(__args, __args_2))
    }
}

impl __invoke_void_return_wrapper<i32> {
    #[inline]
    pub unsafe fn __call<T: Copy>(__args: Ptr<T>, __args_2: i32, __args_3: i32, __args_4: Ptr<bool>) -> i32
    where
        Ptr<T>: InvokeRunWasmI32ShrUOnDifferentRegistersClosure,
    {
        <Ptr<T> as InvokeRunWasmI32ShrUOnDifferentRegistersClosure>::__invoke(__args, __args_2, __args_3, __args_4)
            as i32
    }
}

impl __invoke_void_return_wrapper<isize> {
    #[inline]
    pub unsafe fn __call_test_fast_api_calls_string_closure<T: Copy>(__args: Ptr<T>) -> isize
    where
        Ptr<T>: InvokeTestFastApiCallsStringClosure,
    {
        <Ptr<T> as InvokeTestFastApiCallsStringClosure>::__invoke(__args) as isize
    }

    #[inline]
    pub unsafe fn __call<T: Copy>(__args: Ptr<T>, __args_2: isize, __args_3: isize, __args_4: Ptr<bool>) -> isize
    where
        Ptr<T>: InvokeRunWasmI64ShrUOnDifferentRegistersClosure,
    {
        <Ptr<T> as InvokeRunWasmI64ShrUOnDifferentRegistersClosure>::__invoke(__args, __args_2, __args_3, __args_4)
            as isize
    }
}

impl __invoke_void_return_wrapper<string> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __call<T: Copy>(
        ret: Ptr<string>,
        __args: Ptr<GetKeywordValuesFromLocaleClosure<T>>,
        __args_2: Ptr<i8>,
    ) {
        __invoke_get_keyword_values_from_locale_closure(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper<vector<string, allocator<string>>> {
    #[inline]
    pub unsafe fn __call<T: Copy>(ret: Ptr<vector<string, allocator<string>>>, __args: Ptr<T>)
    where
        Ptr<vector<string, allocator<string>>>: InvokeRunSelftestClosure<T, Ptr<T>>,
    {
        <Ptr<vector<string, allocator<string>>> as InvokeRunSelftestClosure<T, Ptr<T>>>::__invoke(ret, __args);
    }
}

impl __invoke_void_return_wrapper<usize> {
    #[inline]
    pub unsafe fn __call<T: Copy>(__args: Ptr<T>) -> usize
    where
        Ptr<T>: InvokeTestFastApiCallsStringClosure_2,
    {
        <Ptr<T> as InvokeTestFastApiCallsStringClosure_2>::__invoke(__args) as usize
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __invoke_void_return_wrapper<MaybeDirectHandle<T>> {
    #[inline]
    pub unsafe fn __call(
        __args: Option<unsafe fn(*mut isolate::Isolate, *const FormattedValue) -> MaybeDirectHandle<T>>,
        __args_2: Ptr<isolate::Isolate>,
        __args_3: Ptr<FormattedValue>,
    ) -> MaybeDirectHandle<T> {
        __invoke_fn_ref_formatted_value(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __invoke_void_return_wrapper<TNode<T>> {
    #[inline]
    pub unsafe fn __call_ref_2<U: Copy, V: Copy>(__args: Ptr<U>) -> TNode<T>
    where
        TNode<T>: New<TNode<V>, V>,
        Ptr<U>: InvokeGenerateAsyncFromSyncIteratorMethodClosure<V>,
    {
        <TNode<T> as New<TNode<V>, V>>::new(<Ptr<U> as InvokeGenerateAsyncFromSyncIteratorMethodClosure<V>>::__invoke(
            __args,
        ))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_ref_3<U: Copy>(__args: Ptr<U>) -> TNode<T>
    where
        Ptr<U>: InvokeRunPromiseHookClosure,
    {
        Ptr::to(&mut <Ptr<U> as InvokeRunPromiseHookClosure>::__invoke(__args)).to_t_node::<T>()
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_ref_4<U: Copy>(__args: Ptr<U>) -> TNode<T>
    where
        Ptr<U>: InvokeGenerateAsyncFromSyncIteratorMethodClosure_2,
    {
        TNode::from_t_node_undefined_read_only(
            <Ptr<U> as InvokeGenerateAsyncFromSyncIteratorMethodClosure_2>::__invoke(__args),
        )
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_ref_5<U: Copy>(__args: Ptr<U>) -> TNode<T>
    where
        Ptr<U>: InvokeGenerateObjectToStringImplClosure,
    {
        TNode::from_t_node_internalized_string_read_only(<Ptr<U> as InvokeGenerateObjectToStringImplClosure>::__invoke(
            __args,
        ))
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<TNode<Object>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_allocate_cons_string_closure<T: Copy>(__args: Ptr<T>) -> TNode<Object>
    where
        Ptr<T>: InvokeAllocateConsStringClosure,
    {
        TNode::from_t_node_map_read_only(<Ptr<T> as InvokeAllocateConsStringClosure>::__invoke(__args))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call<T: Copy, U: Copy>(
        __args: Ptr<T>,
        __args_2: TNode<Smi>,
        __args_3: TNode<Smi>,
        __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<U>, U>,
        Ptr<T>: InvokeGenerateSubtractWithFeedbackClosure<U>,
    {
        <TNode<Object> as New<TNode<U>, U>>::new(<Ptr<T> as InvokeGenerateSubtractWithFeedbackClosure<U>>::__invoke(
            __args, __args_2, __args_3, __args_4,
        ))
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<TNode<Number>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call<const N: u8, const M: i32>(
        __args: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure<N>>,
        __args_2: TNode<Smi>,
        __args_3: Ptr<TypedCodeAssemblerVariable<Smi>>,
        __args_4: Ptr<CodeAssemblerLabel>,
        __args_5: Ptr<TypedCodeAssemblerVariable<Float64T>>,
    ) -> TNode<Number> {
        TNode::from_t_node_smi(__invoke_increment_or_decrement_closure_smi::<_, M>(
            __args, __args_2, __args_3, __args_4, __args_5,
        ))
    }
}

pub trait InvokeTestBodyClosure<T, U, _Args0, _Args1, const N: i32>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T) -> U;
}

pub trait InvokeRunSelftestClosure<T, _Args0>: Sized {
    unsafe fn __invoke(ret: Ptr<vector<string, allocator<string>>>, __args: _Args0);
}

pub trait InvokeHashNodeClosure<T, _Args0, const N: u16, U, V>: Sized {
    unsafe fn __invoke(__args: Self) -> T;
}

#[cfg(feature = "builtins")]
pub trait InvokeGenerateAsyncFromSyncIteratorMethodClosure_2: Sized {
    unsafe fn __invoke(__args: Self) -> TNode<ReadOnly<Undefined>>;
}

#[cfg(feature = "v8")]
pub trait InvokeGenerateAsyncFromSyncIteratorMethodClosure<T>: Sized {
    unsafe fn __invoke(__args: Self) -> TNode<T>;
}

#[cfg(feature = "builtins")]
pub trait InvokeRunPromiseHookClosure: Sized {
    unsafe fn __invoke(__args: Self) -> CodeAssemblerCheckedNode<Object, true>;
}

#[cfg(feature = "builtins")]
pub trait InvokeGenerateObjectToStringImplClosure: Sized {
    unsafe fn __invoke(__args: Self) -> TNode<ReadOnly<InternalizedString>>;
}

#[cfg(feature = "builtins")]
pub trait InvokeAllocateConsStringClosure: Sized {
    unsafe fn __invoke(__args: Self) -> TNode<ReadOnly<Map>>;
}

pub trait InvokeFn<T, U, V, _Args0, _Args1, _Args2, const N: i32>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U) -> V;
}

#[cfg(feature = "builtins")]
pub trait InvokeGenerateSubtractWithFeedbackClosure<T>: Sized {
    unsafe fn __invoke(
        __args: Self,
        __args_2: TNode<Smi>,
        __args_3: TNode<Smi>,
        __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>,
    ) -> TNode<T>;
}

pub trait InvokeTestFastApiCallsStringClosure: Sized {
    unsafe fn __invoke(__args: Self) -> i32;
}

pub trait InvokeTestFastApiCallsStringClosure_2: Sized {
    unsafe fn __invoke(__args: Self) -> i32;
}

pub trait InvokeRunWasmI32ShrUOnDifferentRegistersClosure: Sized {
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: i32, __args_4: Ptr<bool>) -> u32;
}

pub trait InvokeRunWasmI64ShrUOnDifferentRegistersClosure: Sized {
    unsafe fn __invoke(__args: Self, __args_2: isize, __args_3: isize, __args_4: Ptr<bool>) -> usize;
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> CallWith4Args<T, U, V, W, bool, Ptr<T>> for __invoke_void_return_wrapper<bool>
where
    Ptr<T>: InvokeAnalyzeClosure<U, V, W, bool, U, V, W>,
{
    #[inline(always)]
    unsafe fn __call(__args: Ptr<T>, __args_2: U, __args_3: V, __args_4: W) -> bool {
        __invoke_void_return_wrapper::<bool>::__call_2::<U, V, W, T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(__invoke_void_return_wrapper<TNode<Object>> as CallWith4Args<BinaryOpAssemblerGenerateDivideWithFeedbackClosure, TNode<Smi>, TNode<Smi>, Ptr<TypedCodeAssemblerVariable<Smi>>, TNode<Object>, Ptr<BinaryOpAssemblerGenerateDivideWithFeedbackClosure>>: __call(__args: Ptr<BinaryOpAssemblerGenerateDivideWithFeedbackClosure>, __args_2: TNode<Smi>, __args_3: TNode<Smi>, __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>) -> TNode<Object> = Self::__call_2::<TNode<Smi>, TNode<Smi>, Ptr<TypedCodeAssemblerVariable<Smi>>, BinaryOpAssemblerGenerateDivideWithFeedbackClosure>);
#[cfg(feature = "builtins")]
rt::forward!(__invoke_void_return_wrapper<TNode<JSAny>> as CallWith4Args<rt::MemberFn, Ptr<ArrayBuiltinsAssembler>, TNode<Object>, TNode<UintPtrT>, TNode<JSAny>, Ptr<rt::MemberFn>>: __call(__args: Ptr<rt::MemberFn>, __args_2: Ptr<ArrayBuiltinsAssembler>, __args_3: TNode<Object>, __args_4: TNode<UintPtrT>) -> TNode<JSAny> = Self::__call_2::<Ptr<ArrayBuiltinsAssembler>, TNode<Object>, TNode<UintPtrT>, rt::MemberFn>);
#[cfg(feature = "cctest")]
rt::forward!(__invoke_void_return_wrapper<f64> as CallWithArgsAndArgs<TestFastApiCallsStringClosure_3, f64, Ptr<TestFastApiCallsStringClosure_3>, ()>: __call(__args: Ptr<TestFastApiCallsStringClosure_3>) -> f64 = Self::__call);
#[cfg(feature = "cctest")]
rt::forward!(__invoke_void_return_wrapper<f32> as CallWithArgsAndArgs<TestFastApiCallsStringClosure_2, f32, Ptr<TestFastApiCallsStringClosure_2>, ()>: __call(__args: Ptr<TestFastApiCallsStringClosure_2>) -> f32 = Self::__call);

impl<T: Copy> CallWith4Args<T, i32, i32, Ptr<bool>, i32, Ptr<T>> for __invoke_void_return_wrapper<i32>
where
    Ptr<T>: InvokeRunWasmI32ShrUOnDifferentRegistersClosure,
{
    #[inline(always)]
    unsafe fn __call(__args: Ptr<T>, __args_2: i32, __args_3: i32, __args_4: Ptr<bool>) -> i32 {
        __invoke_void_return_wrapper::<i32>::__call::<T>(__args, __args_2, __args_3, __args_4)
    }
}

impl<T: Copy> CallWithArgsAndArgs<T, isize, Ptr<T>, ()> for __invoke_void_return_wrapper<isize>
where
    Ptr<T>: InvokeTestFastApiCallsStringClosure,
{
    #[inline(always)]
    unsafe fn __call(__args: Ptr<T>) -> isize {
        __invoke_void_return_wrapper::<isize>::__call_test_fast_api_calls_string_closure::<T>(__args)
    }
}

impl<T: Copy> CallWith4Args<T, isize, isize, Ptr<bool>, isize, Ptr<T>> for __invoke_void_return_wrapper<isize>
where
    Ptr<T>: InvokeRunWasmI64ShrUOnDifferentRegistersClosure,
{
    #[inline(always)]
    unsafe fn __call(__args: Ptr<T>, __args_2: isize, __args_3: isize, __args_4: Ptr<bool>) -> isize {
        __invoke_void_return_wrapper::<isize>::__call::<T>(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "cctest")]
rt::forward!(__invoke_void_return_wrapper<u32> as CallWithArgsAndArgs<TestFastApiCallsStringClosure, u32, Ptr<TestFastApiCallsStringClosure>, ()>: __call(__args: Ptr<TestFastApiCallsStringClosure>) -> u32 = Self::__call);

impl<T: Copy> CallWithArgsAndArgs<T, usize, Ptr<T>, ()> for __invoke_void_return_wrapper<usize>
where
    Ptr<T>: InvokeTestFastApiCallsStringClosure_2,
{
    #[inline(always)]
    unsafe fn __call(__args: Ptr<T>) -> usize { __invoke_void_return_wrapper::<usize>::__call::<T>(__args) }
}

#[cfg(feature = "v8")]
impl<U: Copy, T: Copy, V: Copy> CallWithArgsAndArgs<U, TNode<T>, Ptr<U>, V> for __invoke_void_return_wrapper<TNode<T>>
where
    TNode<T>: New<TNode<V>, V>,
    Ptr<U>: InvokeGenerateAsyncFromSyncIteratorMethodClosure<V>,
{
    #[inline(always)]
    unsafe fn __call(__args: Ptr<U>) -> TNode<T> {
        __invoke_void_return_wrapper::<TNode<T>>::__call_ref_2::<U, V>(__args)
    }
}

#[cfg(feature = "builtins")]
rt::forward!(__invoke_void_return_wrapper<TNode<Object>> as CallWith4Args<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure, TNode<Smi>, TNode<Smi>, Ptr<TypedCodeAssemblerVariable<Smi>>, TNode<Object>, Ptr<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure>>: __call(__args: Ptr<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure>, __args_2: TNode<Smi>, __args_3: TNode<Smi>, __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>) -> TNode<Object> = Self::__call::<BinaryOpAssemblerGenerateSubtractWithFeedbackClosure, Number>);
#[cfg(feature = "builtins")]
rt::forward!(__invoke_void_return_wrapper<TNode<Object>> as CallWith4Args<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure, TNode<Smi>, TNode<Smi>, Ptr<TypedCodeAssemblerVariable<Smi>>, TNode<Object>, Ptr<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure>>: __call(__args: Ptr<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure>, __args_2: TNode<Smi>, __args_3: TNode<Smi>, __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>) -> TNode<Object> = Self::__call::<BinaryOpAssemblerGenerateMultiplyWithFeedbackClosure, Number>);
#[cfg(feature = "builtins")]
rt::forward!(__invoke_void_return_wrapper<TNode<Object>> as CallWith4Args<BinaryOpAssemblerGenerateModulusWithFeedbackClosure, TNode<Smi>, TNode<Smi>, Ptr<TypedCodeAssemblerVariable<Smi>>, TNode<Object>, Ptr<BinaryOpAssemblerGenerateModulusWithFeedbackClosure>>: __call(__args: Ptr<BinaryOpAssemblerGenerateModulusWithFeedbackClosure>, __args_2: TNode<Smi>, __args_3: TNode<Smi>, __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>) -> TNode<Object> = Self::__call::<BinaryOpAssemblerGenerateModulusWithFeedbackClosure, Number>);
#[cfg(feature = "builtins")]
rt::forward!(__invoke_void_return_wrapper<TNode<Object>> as CallWith4Args<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure, TNode<Smi>, TNode<Smi>, Ptr<TypedCodeAssemblerVariable<Smi>>, TNode<Object>, Ptr<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure>>: __call(__args: Ptr<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure>, __args_2: TNode<Smi>, __args_3: TNode<Smi>, __args_4: Ptr<TypedCodeAssemblerVariable<Smi>>) -> TNode<Object> = Self::__call::<BinaryOpAssemblerGenerateExponentiateWithFeedbackClosure, HeapNumber>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeVoidReturnWrapperVoid {
    pub _empty: u8,
}

impl InvokeVoidReturnWrapperVoid {
    #[inline]
    pub unsafe fn __call_2<T: Copy, U: Copy>(__args: T)
    where
        T: Invoke<Ptr<U>>,
    {
        <T as Invoke<Ptr<U>>>::__invoke(__args);
    }

    #[inline]
    pub unsafe fn __call_true<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy>(
        __args: Ptr<T>,
        __args_2: _Args1,
        __args_3: U,
    ) where
        Ptr<T>: InvokeTryEmitInlineSmiCompareClosure<_Args1, U, _Args2>,
    {
        <Ptr<T> as InvokeTryEmitInlineSmiCompareClosure<_Args1, U, _Args2>>::__invoke(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call<_Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(__args: T, __args_2: U)
    where
        T: InvokeHandleReplacementFieldClosure<U, Ptr<V>, _Args1, W>,
    {
        <T as InvokeHandleReplacementFieldClosure<U, Ptr<V>, _Args1, W>>::__invoke(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_3<_Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, T: Copy, U: Copy>(
        __args: T,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: _Args3,
        __args_5: _Args4,
    ) where
        T: InvokeGenerateAsyncFromSyncIteratorPrototypeReturnImplClosure<_Args1, _Args2, _Args3, _Args4, Ptr<U>>,
    {
        <T as InvokeGenerateAsyncFromSyncIteratorPrototypeReturnImplClosure<_Args1, _Args2, _Args3, _Args4, Ptr<U>>>::__invoke(__args, __args_2, __args_3, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __call_void<_Args1: Copy, _Args2: Copy, _Args3: Copy, T: Copy>(
        __args: Ptr<T>,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: _Args3,
    ) where
        Ptr<T>: InvokeFindOrderedHashTableEntryForSmiKeyClosure<_Args1, _Args2, _Args3>,
    {
        <Ptr<T> as InvokeFindOrderedHashTableEntryForSmiKeyClosure<_Args1, _Args2, _Args3>>::__invoke(
            __args, __args_2, __args_3, __args_4,
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_int32_t<T: Copy, U: Copy>(
        __args: Ptr<T>,
        __args_2: TNode<JSAnyNotSmi>,
        __args_3: TNode<JSAnyNotSmi>,
        __args_4: TNode<Map>,
        __args_5: TNode<Int32T>,
        __args_6: TNode<U>,
        __args_7: Ptr<CodeAssemblerLabel>,
        __args_8: Ptr<CodeAssemblerLabel>,
    ) where
        Ptr<T>: InvokeGenerateGetPropertyImplClosure<U, TNode<U>>,
    {
        <Ptr<T> as InvokeGenerateGetPropertyImplClosure<U, TNode<U>>>::__invoke(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
        );
    }
}

pub trait Invoke<_Args0>: Sized {
    unsafe fn __invoke(__args: Self);
}

pub trait InvokeTryEmitInlineSmiCompareClosure<_Args1, T, _Args2>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: T);
}

pub trait InvokeGenerateAsyncFromSyncIteratorPrototypeReturnImplClosure<_Args1, _Args2, _Args3, _Args4, _Args0>:
    Sized
{
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2, __args_4: _Args3, __args_5: _Args4);
}

pub trait InvokeFindOrderedHashTableEntryForSmiKeyClosure<_Args1, _Args2, _Args3>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2, __args_4: _Args3);
}

#[cfg(feature = "builtins")]
pub trait InvokeGenerateGetPropertyImplClosure<T, _Args5>: Sized {
    unsafe fn __invoke(
        __args: Self,
        __args_2: TNode<JSAnyNotSmi>,
        __args_3: TNode<JSAnyNotSmi>,
        __args_4: TNode<Map>,
        __args_5: TNode<Int32T>,
        __args_6: _Args5,
        __args_7: Ptr<CodeAssemblerLabel>,
        __args_8: Ptr<CodeAssemblerLabel>,
    );
}

pub trait CallWith4Args<T, _Args1, _Args2, _Args3, _Ret, _Args0>: Sized {
    unsafe fn __call(__args: _Args0, __args_2: _Args1, __args_3: _Args2, __args_4: _Args3) -> _Ret;
}

pub trait CallWithArgsAndArgs<T, _Ret, _Args0, U>: Sized {
    unsafe fn __call(__args: _Args0) -> _Ret;
}

#[inline]
pub unsafe fn __invoke_r_5<_Ret: Copy, _Args1: Copy, T: Copy, U: Copy, V: Copy, const N: i32>(
    __args: T,
    __args_2: U,
) -> _Ret
where
    T: InvokeTestBodyClosure<U, _Ret, Ptr<V>, _Args1, N>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_3::<_Args1, T, U, V, N>(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_2<_Ret: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(__args: T) -> _Ret
where
    T: InvokeHashNodeClosure<_Ret, Ptr<U>, 0, V, W>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_ref::<T, U, V, W>(__args)
}

#[inline]
pub unsafe fn __invoke_r_4<_Ret: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, T: Copy>(
    __args: Ptr<T>,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
) -> _Ret
where
    __invoke_void_return_wrapper<_Ret>: CallWith4Args<T, _Args1, _Args2, _Args3, _Ret, Ptr<T>>,
{
    <__invoke_void_return_wrapper<_Ret> as CallWith4Args<T, _Args1, _Args2, _Args3, _Ret, Ptr<T>>>::__call(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_r<_Ret: Copy, _Args1: Copy, _Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, const N: i32>(
    __args: T,
    __args_2: U,
    __args_3: V,
) -> _Ret
where
    T: InvokeFn<U, V, _Ret, Ptr<W>, _Args1, _Args2, N>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_ref_6::<_Args1, _Args2, T, U, V, W, N>(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_3<_Ret: Copy, T: Copy, U: Copy>(__args: Ptr<T>) -> _Ret
where
    __invoke_void_return_wrapper<_Ret>: CallWithArgsAndArgs<T, _Ret, Ptr<T>, U>,
{
    <__invoke_void_return_wrapper<_Ret> as CallWithArgsAndArgs<T, _Ret, Ptr<T>, U>>::__call(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_r_str<T: Copy>(
    ret: Ptr<string>,
    __args: Ptr<GetKeywordValuesFromLocaleClosure<T>>,
    __args_2: Ptr<i8>,
) {
    __invoke_void_return_wrapper::<string>::__call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_string<T: Copy>(ret: Ptr<vector<string, allocator<string>>>, __args: Ptr<T>)
where
    Ptr<vector<string, allocator<string>>>: InvokeRunSelftestClosure<T, Ptr<T>>,
{
    __invoke_void_return_wrapper::<vector<string, allocator<string>>>::__call(ret, __args);
}

#[inline]
pub unsafe fn __invoke_r_move<_Ret: Copy, _Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: T,
    __args_2: _Args1,
) -> _Ret
where
    _Ret: New<U, V>,
    T: InvokeTestBodyClosure<_Args1, U, Ptr<W>, _Args1, 0>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_move::<_Args1, T, U, V, W>(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_r_fn<T: Copy>(
    __args: Option<unsafe fn(*mut isolate::Isolate, *const FormattedValue) -> MaybeDirectHandle<T>>,
    __args_2: Ptr<isolate::Isolate>,
    __args_3: Ptr<FormattedValue>,
) -> MaybeDirectHandle<T> {
    __invoke_void_return_wrapper::<MaybeDirectHandle<T>>::__call(__args, __args_2, __args_3)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_t_node<T: Copy, U: Copy>(__args: Ptr<T>) -> TNode<U>
where
    Ptr<T>: InvokeRunPromiseHookClosure,
{
    __invoke_void_return_wrapper::__call_ref_3(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_t_node_2<T: Copy, U: Copy>(__args: Ptr<T>) -> TNode<U>
where
    Ptr<T>: InvokeGenerateAsyncFromSyncIteratorMethodClosure_2,
{
    __invoke_void_return_wrapper::__call_ref_4(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_t_node_3<T: Copy, U: Copy>(__args: Ptr<T>) -> TNode<U>
where
    Ptr<T>: InvokeGenerateObjectToStringImplClosure,
{
    __invoke_void_return_wrapper::__call_ref_5(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_object<T: Copy>(__args: Ptr<T>) -> TNode<Object>
where
    Ptr<T>: InvokeAllocateConsStringClosure,
{
    __invoke_void_return_wrapper::__call_allocate_cons_string_closure(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_code_assembler_label<const N: u8, const M: i32>(
    __args: Ptr<UnaryOpAssemblerImplIncrementOrDecrementClosure<N>>,
    __args_2: TNode<Smi>,
    __args_3: Ptr<TypedCodeAssemblerVariable<Smi>>,
    __args_4: Ptr<CodeAssemblerLabel>,
    __args_5: Ptr<TypedCodeAssemblerVariable<Float64T>>,
) -> TNode<Number> {
    __invoke_void_return_wrapper::<TNode<Number>>::__call::<_, M>(__args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __invoke_r_void<T: Copy, U: Copy>(__args: T)
where
    T: Invoke<Ptr<U>>,
{
    InvokeVoidReturnWrapperVoid::__call_2::<_, U>(__args);
}

#[inline]
pub unsafe fn __invoke_r_ref<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy>(
    __args: Ptr<T>,
    __args_2: _Args1,
    __args_3: U,
) where
    Ptr<T>: InvokeTryEmitInlineSmiCompareClosure<_Args1, U, _Args2>,
{
    InvokeVoidReturnWrapperVoid::__call_true::<_, _Args2, _, _>(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_3<_Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(__args: T, __args_2: U)
where
    T: InvokeHandleReplacementFieldClosure<U, Ptr<V>, _Args1, W>,
{
    InvokeVoidReturnWrapperVoid::__call::<_Args1, T, _, V, W>(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_2<_Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, T: Copy, U: Copy>(
    __args: T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) where
    T: InvokeGenerateAsyncFromSyncIteratorPrototypeReturnImplClosure<_Args1, _Args2, _Args3, _Args4, Ptr<U>>,
{
    InvokeVoidReturnWrapperVoid::__call_3::<_, _, _, _, T, U>(__args, __args_2, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_r_void_ref<_Args1: Copy, _Args2: Copy, _Args3: Copy, T: Copy>(
    __args: Ptr<T>,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
) where
    Ptr<T>: InvokeFindOrderedHashTableEntryForSmiKeyClosure<_Args1, _Args2, _Args3>,
{
    InvokeVoidReturnWrapperVoid::__call_void(__args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_map<T: Copy, U: Copy>(
    __args: Ptr<T>,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<U>,
    __args_7: Ptr<CodeAssemblerLabel>,
    __args_8: Ptr<CodeAssemblerLabel>,
) where
    Ptr<T>: InvokeGenerateGetPropertyImplClosure<U, TNode<U>>,
{
    InvokeVoidReturnWrapperVoid::__call_int32_t(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[cfg(feature = "unittests")]
rt::forward!(A11F8 as IsSameV_8: value() -> &'static rt::Const<bool> = &IS_SAME_V_C0_A11F8_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A11F8 as IsSameV_2: value() -> &'static rt::Const<bool> = &IS_SAME_V_A11F8_A11F8_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A11F8 as IsSameV: value() -> &'static rt::Const<bool> = &IS_SAME_V_B11F8_A11F8_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A11F8 as IsSameV_7: value() -> &'static rt::Const<bool> = &IS_SAME_V_D0_A11F8_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A11F8 as IsSameV_6: value() -> &'static rt::Const<bool> = &IS_SAME_V_A1_A11F8_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A11F8 as IsSameV_5: value() -> &'static rt::Const<bool> = &IS_SAME_V_C1_A11F8_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A11F8 as IsSameV_9: value() -> &'static rt::Const<bool> = &IS_SAME_V_B0_A11F8_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A11F8 as IsSameV_4: value() -> &'static rt::Const<bool> = &IS_SAME_V_B0100_A11F8_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A11F8 as IsSameV_3: value() -> &'static rt::Const<bool> = &IS_SAME_V_D0100_A11F8_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A11F8 as IsSameV_10: value() -> &'static rt::Const<bool> = &IS_SAME_V_A0_A11F8_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(C1 as IsSameV_8: value() -> &'static rt::Const<bool> = &IS_SAME_V_C0_C1_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(C1 as IsSameV_2: value() -> &'static rt::Const<bool> = &IS_SAME_V_A11F8_C1_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(C1 as IsSameV: value() -> &'static rt::Const<bool> = &IS_SAME_V_B11F8_C1_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(C1 as IsSameV_7: value() -> &'static rt::Const<bool> = &IS_SAME_V_D0_C1_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(C1 as IsSameV_6: value() -> &'static rt::Const<bool> = &IS_SAME_V_A1_C1_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(C1 as IsSameV_5: value() -> &'static rt::Const<bool> = &IS_SAME_V_C1_C1_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(C1 as IsSameV_9: value() -> &'static rt::Const<bool> = &IS_SAME_V_B0_C1_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(C1 as IsSameV_4: value() -> &'static rt::Const<bool> = &IS_SAME_V_B0100_C1_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(C1 as IsSameV_3: value() -> &'static rt::Const<bool> = &IS_SAME_V_D0100_C1_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(C1 as IsSameV_10: value() -> &'static rt::Const<bool> = &IS_SAME_V_A0_C1_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0 as IsSameV_8: value() -> &'static rt::Const<bool> = &IS_SAME_V_C0_B0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0 as IsSameV_2: value() -> &'static rt::Const<bool> = &IS_SAME_V_A11F8_B0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0 as IsSameV: value() -> &'static rt::Const<bool> = &IS_SAME_V_B11F8_B0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0 as IsSameV_7: value() -> &'static rt::Const<bool> = &IS_SAME_V_D0_B0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0 as IsSameV_6: value() -> &'static rt::Const<bool> = &IS_SAME_V_A1_B0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0 as IsSameV_5: value() -> &'static rt::Const<bool> = &IS_SAME_V_C1_B0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0 as IsSameV_9: value() -> &'static rt::Const<bool> = &IS_SAME_V_B0_B0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0 as IsSameV_4: value() -> &'static rt::Const<bool> = &IS_SAME_V_B0100_B0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0 as IsSameV_3: value() -> &'static rt::Const<bool> = &IS_SAME_V_D0100_B0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0 as IsSameV_10: value() -> &'static rt::Const<bool> = &IS_SAME_V_A0_B0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0100 as IsSameV_8: value() -> &'static rt::Const<bool> = &IS_SAME_V_C0_B0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0100 as IsSameV_2: value() -> &'static rt::Const<bool> = &IS_SAME_V_A11F8_B0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0100 as IsSameV: value() -> &'static rt::Const<bool> = &IS_SAME_V_B11F8_B0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0100 as IsSameV_7: value() -> &'static rt::Const<bool> = &IS_SAME_V_D0_B0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0100 as IsSameV_6: value() -> &'static rt::Const<bool> = &IS_SAME_V_A1_B0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0100 as IsSameV_5: value() -> &'static rt::Const<bool> = &IS_SAME_V_C1_B0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0100 as IsSameV_9: value() -> &'static rt::Const<bool> = &IS_SAME_V_B0_B0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0100 as IsSameV_4: value() -> &'static rt::Const<bool> = &IS_SAME_V_B0100_B0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0100 as IsSameV_3: value() -> &'static rt::Const<bool> = &IS_SAME_V_D0100_B0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(B0100 as IsSameV_10: value() -> &'static rt::Const<bool> = &IS_SAME_V_A0_B0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(D0100 as IsSameV_8: value() -> &'static rt::Const<bool> = &IS_SAME_V_C0_D0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(D0100 as IsSameV_2: value() -> &'static rt::Const<bool> = &IS_SAME_V_A11F8_D0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(D0100 as IsSameV: value() -> &'static rt::Const<bool> = &IS_SAME_V_B11F8_D0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(D0100 as IsSameV_7: value() -> &'static rt::Const<bool> = &IS_SAME_V_D0_D0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(D0100 as IsSameV_6: value() -> &'static rt::Const<bool> = &IS_SAME_V_A1_D0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(D0100 as IsSameV_5: value() -> &'static rt::Const<bool> = &IS_SAME_V_C1_D0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(D0100 as IsSameV_9: value() -> &'static rt::Const<bool> = &IS_SAME_V_B0_D0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(D0100 as IsSameV_4: value() -> &'static rt::Const<bool> = &IS_SAME_V_B0100_D0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(D0100 as IsSameV_3: value() -> &'static rt::Const<bool> = &IS_SAME_V_D0100_D0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(D0100 as IsSameV_10: value() -> &'static rt::Const<bool> = &IS_SAME_V_A0_D0100_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A0 as IsSameV_8: value() -> &'static rt::Const<bool> = &IS_SAME_V_C0_A0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A0 as IsSameV_2: value() -> &'static rt::Const<bool> = &IS_SAME_V_A11F8_A0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A0 as IsSameV: value() -> &'static rt::Const<bool> = &IS_SAME_V_B11F8_A0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A0 as IsSameV_7: value() -> &'static rt::Const<bool> = &IS_SAME_V_D0_A0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A0 as IsSameV_6: value() -> &'static rt::Const<bool> = &IS_SAME_V_A1_A0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A0 as IsSameV_5: value() -> &'static rt::Const<bool> = &IS_SAME_V_C1_A0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A0 as IsSameV_9: value() -> &'static rt::Const<bool> = &IS_SAME_V_B0_A0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A0 as IsSameV_4: value() -> &'static rt::Const<bool> = &IS_SAME_V_B0100_A0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A0 as IsSameV_3: value() -> &'static rt::Const<bool> = &IS_SAME_V_D0100_A0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(A0 as IsSameV_10: value() -> &'static rt::Const<bool> = &IS_SAME_V_A0_A0_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(() as IsSameV_8: value() -> &'static rt::Const<bool> = &IS_SAME_V_C0_VOID_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(() as IsSameV_2: value() -> &'static rt::Const<bool> = &IS_SAME_V_A11_F8_VOID_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(() as IsSameV: value() -> &'static rt::Const<bool> = &IS_SAME_V_B11_F8_VOID_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(() as IsSameV_7: value() -> &'static rt::Const<bool> = &IS_SAME_V_D0_VOID_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(() as IsSameV_6: value() -> &'static rt::Const<bool> = &IS_SAME_V_A1_VOID_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(() as IsSameV_5: value() -> &'static rt::Const<bool> = &IS_SAME_V_C1_VOID_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(() as IsSameV_9: value() -> &'static rt::Const<bool> = &IS_SAME_V_B0_VOID_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(() as IsSameV_4: value() -> &'static rt::Const<bool> = &IS_SAME_V_B0100_VOID_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(() as IsSameV_3: value() -> &'static rt::Const<bool> = &IS_SAME_V_D0100_VOID_STATIC);
#[cfg(feature = "unittests")]
rt::forward!(() as IsSameV_10: value() -> &'static rt::Const<bool> = &IS_SAME_V_A0_VOID_STATIC);

pub unsafe fn __as_transparent<_ArgumentType: Copy, T: Copy>(
    p1: __map_value_compare<_ArgumentType, pair<_ArgumentType, T>, less<_ArgumentType>>,
) -> __map_value_compare<_ArgumentType, pair<_ArgumentType, T>, functional::LessVoid> {
    __map_value_compare::new()
}

pub unsafe fn __as_transparent_less<_ArgumentType: Copy>(p1: less<_ArgumentType>) -> functional::LessVoid {
    rt::zeroed!(functional::LessVoid)
}

#[inline]
pub unsafe fn __to_unsigned_like_i32(__x: i32) -> u32 { __x as u32 }

#[inline]
pub unsafe fn __to_unsigned_like(__x: isize) -> usize { __x as usize }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __type_list<_Types0, _Types1> {
    pub _empty: u8,
    pub _of: PhantomData<(_Types0, _Types1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __type_list_3<_Types0, _Types1, _Types2> {
    pub _empty: u8,
    pub _of: PhantomData<(_Types0, _Types1, _Types2)>,
}

#[cfg(feature = "shell")]
pub type TypeListPromise = __type_list_3<Global<Promise>, Global<Message>, Global<Value>>;

#[cfg(feature = "builtins")]
pub type TypeListJSAny = __type_list_3<TNode<JSAny>, TNode<IntPtrT>, TNode<IntPtrT>>;

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/type_traits.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
