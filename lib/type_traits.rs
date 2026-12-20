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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{Destroy, DriverActionKind, EdgeKind};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::commands::roundtrip_command;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::experimental::redline::core_::{builder, tunable};
use crate::experimental::redline::fast::scope;
use crate::include::v8_local_handle::New;
use crate::lib::{functional, utility};
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::algorithm::{AllOfClosure, FindGenericClosure, LessVoid, __equal_to};
use crate::lib::array::array;
use crate::lib::functional::{
    EqualToVoid, RangesLess, __bind_front_t, __identity, __perfect_forward_impl, function_2, function_3, function_4,
    function_6, identity, less, not_equal_to, plus,
};
use crate::lib::list::{ListI8TupleAllocator, list};
use crate::lib::map::__map_value_compare;
use crate::lib::memory::{allocator, shared_ptr};
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    MakeFromTupleClosure, TupleI16I32Str, TupleImpl0, TupleImpl1_2, TupleImplUsize, tuple, tuple_10, tuple_2, tuple_7,
    tuple_9,
};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorI16Allocator, vector};
use crate::src::base::{container_utils, iterator};
use crate::src::base::iterator::TupleIteratorDerefClosure;
use crate::src::builtins::{builtins_array_gen, builtins_collections_gen};
use crate::src::builtins::builtins_array_gen::Call_2;
use crate::src::codegen::signature::Eq;
use crate::src::common::globals::VariableMode;
use crate::src::compiler::turboshaft::wasm_wrappers;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::src::sysinfo::GetCPUCyclesPerSecondClosure;
#[cfg(feature = "builtins")]
use crate::src::builtins::{builtins_async_iterator_gen, builtins_internal_gen};
#[cfg(feature = "builtins")]
use crate::src::codegen::code_stub_assembler;
#[cfg(feature = "builtins")]
use crate::src::ic::unary_op_assembler;
#[cfg(feature = "builtins")]
use crate::src::ic::unary_op_assembler::{
    UnaryOpAssemblerImplIncrementOrDecrementClosure, UnaryOpAssemblerImplNegateClosure,
};
#[cfg(feature = "fuzzers")]
use crate::test_::fuzzer::copies::lib::type_traits::{
    __invoke_void_equal_to___convert_to_bool_i32, __invoke_void_equal_to___convert_to_bool_string,
    __invoke_void_not_equal_to___convert_to_bool_i32, __invoke_void_not_equal_to___convert_to_bool_string,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::BuilderSlot;
#[cfg(feature = "redline")]
use crate::experimental::redline::corpus::corpus::OnAddedClosure;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "redline")]
use crate::experimental::redline::mutators::probing::ProbingMutatorMutateClosure_2;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::TestSuiteRunClosure;
#[cfg(feature = "tests")]
use crate::lib::format::SubstituteArgIdClosure;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::lib::type_traits::__invoke_rtf80_substitute_arg_id_closure;
#[cfg(feature = "torque_base")]
use crate::src::torque::{implementation_visitor, types};
#[cfg(feature = "torque_base")]
use crate::src::torque::copies::lib::type_traits;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::ExternMacro;
#[cfg(feature = "torque_base")]
use crate::src::torque::rust_generator::NameOverloadsClosure;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::internal::uniform_helper::{
    IntervalClosedOpenTag, UniformDistributionWrapper, UniformUpperBound,
};
#[cfg(feature = "unittests")]
use crate::lib::absl::random::uniform_int_distribution::New_2;
#[cfg(feature = "unittests")]
use crate::lib::functional::function_44;
#[cfg(feature = "unittests")]
use crate::lib::list::{ListI8VariantTupleAllocator, ListVariant};
#[cfg(feature = "unittests")]
use crate::lib::variant::TraitsTuple;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::operations::{
    OpMaskT1294784892869017682, OpMaskT282574488338514, OpMaskT4294967378MyFakeOp, OpMaskT72057598332895314,
    OpMaskT72077350887489618, OpMaskT82_18446744069414584575,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::api::api_wasm_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::api::isolate_unittest::IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::logging_unittest::TestClass1;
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
    IS_SAME_V_D0_D0100_STATIC, IS_SAME_V_D0_VOID_STATIC, __invoke_constructor_of_closure, __invoke_isolate,
    __invoke_node, __invoke_number_format_span, __invoke_object, __invoke_test_class1, __invoke_usize_impl_ref,
    __invoke_usize_once_impl_std_function_adaptor_ref,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::VariantElementOfImplCorpusTypeTupleTuple;
#[cfg(feature = "unittests")]
use crate::test_::unittests::interpreter::bytecode_generator_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::value_serializer_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::value_serializer_unittest::ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::parser::scanner_streams_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::{compilation_cache_unittest, liftoff_inspection_unittest, run_wasm_unittest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::c_wasm_entry_unittest::CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::{register_absl_fuzzing_mocks, runtime};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplInitClosureConstructorOfClosure, AggregateOfImplInitClosureDriverActionKind,
    AggregateOfImplInitClosureU8, Call_21, Call_8,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImplBool};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImplConstructorOfClosure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{NextStateClosure, StateTransition};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::register_absl_fuzzing_mocks::ImplUniform;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImplInput;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    IgnoreArgs, OnceAction, OnceActionIgnoreIncomingArguments, OnceActionIgnoreIncomingArgumentsReduction,
    OnceActionStdFunctionAdaptor, OnceActionStdFunctionAdaptorUsize, ReturnActionImpl,
    ReturnActionImplSharedArrayBuffer, ReturnActionImplU32, ReturnActionOnceImplU32,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::TypedExpectationActionAdaptor;
#[cfg(feature = "v8")]
use crate::experimental::redline::commands::{selftest_command, selftest_selection};
#[cfg(feature = "v8")]
use crate::experimental::redline::engine::fuzzer;
#[cfg(feature = "v8")]
use crate::experimental::redline::mutators::explore;
#[cfg(feature = "v8")]
use crate::experimental::redline::mutators::explore::ExploreMutatorMutateClosure;
#[cfg(feature = "v8")]
use crate::include::v8_object;
#[cfg(feature = "v8")]
use crate::include::v8_array_buffer::SharedArrayBuffer;
#[cfg(feature = "v8")]
use crate::include::v8_callbacks::CrashKeySize;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, MaybeLocal};
#[cfg(feature = "v8")]
use crate::include::v8_maybe::Maybe;
#[cfg(feature = "v8")]
use crate::include::v8_message::Message;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_promise::Promise;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::MemoryRange;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::lib::variant;
#[cfg(feature = "v8")]
use crate::lib::memory::{
    UniquePtrDuration, UniquePtrInstant, UniquePtrParsedDate, UniquePtrParsedDateTime, UniquePtrParsedZonedDateTime,
    UniquePtrPlainTime,
};
#[cfg(feature = "v8")]
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::FormattedValue;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::OwnedRelativeTo;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::TemporalError;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err,
Ok, result};
#[cfg(feature = "v8")]
use crate::lib::tree::TreeConstIteratorBlock;
#[cfg(feature = "v8")]
use crate::lib::tuple::{TupleOptionalObjectRef, TupleWord32VWord32};
#[cfg(feature = "v8")]
use crate::lib::variant::{
    CtorGenericConstructClosure, DestroyClosure, __alt, __base, __convert_to_bool, __copy_constructor,
    __move_constructor, __traits, __traits_2, __traits_3, __value_visitor, monostate,
};
#[cfg(feature = "v8")]
use crate::src::api::api;
#[cfg(feature = "v8")]
use crate::src::base::iterator::TupleIteratorDerefClosureMapRef;
#[cfg(feature = "v8")]
use crate::src::base::string_format::{FormattedStringPart, FormattedStringPartI8};
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::{Float64T, Int32T, IntPtrT, TNode, TNodeNumber};
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::Register;
#[cfg(feature = "v8")]
use crate::src::compiler::js_operator;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, CasesSortedByValueClosure};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{
    InactiveLiveRangeOrdering, LifetimePosition, LiveRange, LiveRangeOrdering, LiveRangeSplitAtClosure,
    NextUsePositionClosure, TopLevelLiveRange, UseInterval, UsePosition,
};
#[cfg(feature = "v8")]
use crate::src::compiler::code_assembler::{CodeAssemblerCheckedNode, CodeAssemblerLabel, TypedCodeAssemblerVariable};
#[cfg(feature = "v8")]
use crate::src::compiler::graph_reducer::Reduction;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{JSFunctionRef, MapRef, ObjectRef, OptionalRef};
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::node_observer::{NodeObserverObservation, ObservableNodeState};
#[cfg(feature = "v8")]
use crate::src::compiler::turbofan_types::Type;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::{assembler, phase};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assembler::ResolveAllClosure;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducerReduceInputGraphBranchClosure;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, ConstOrVWord32, OpIndex, V, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducerTryMatchHeapObjectClosure;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::SwitchOpCase;
#[cfg(feature = "v8")]
use crate::src::copies::lib::algorithm::{MaxElementCallClosure, UpperBoundCallClosure};
#[cfg(feature = "v8")]
use crate::src::copies::lib::functional::logical_not;
#[cfg(feature = "v8")]
use crate::src::copies::lib::type_traits::{
    __invoke_binary_operation_hint, __invoke_builtin_string_prototype_char_code_or_code_point_at_mode,
    __invoke_canonical_type, __invoke_canonical_value_type, __invoke_check_value_equals_string,
    __invoke_compare_operation_hint, __invoke_debug_side_table_entry, __invoke_f32, __invoke_f64, __invoke_i8,
    __invoke_live_range, __invoke_monostate, __invoke_object_conversion, __invoke_op_index,
    __invoke_register_maglev_assembler, __invoke_register_map_ref, __invoke_register_register_snapshot,
    __invoke_register_snapshot_migrate_map_if_needed, __invoke_register_snapshot_register_zone_label_ref,
    __invoke_register_snapshot_zone_label_ref_i32, __invoke_register_snapshot_zone_label_ref_register,
    __invoke_source_position_tuple, __invoke_top_level_live_range, __invoke_u16, __invoke_u32_ref,
    __invoke_u8_equal_to, __invoke_use_interval, __invoke_usize, __invoke_usize_logical_not_ref, __invoke_value_type,
    __invoke_zone_label_ref_builtin, __invoke_zone_label_ref_fn, __invoke_zone_label_ref_i32_trusted_pointer_tag,
    __invoke_zone_label_ref_i32_value_is_compressed, __invoke_zone_label_ref_reduce_interrupt_budget_type,
    __invoke_zone_label_ref_register_checked_internalized_string, __invoke_zone_label_ref_register_register,
};
#[cfg(feature = "v8")]
use crate::src::debug::debug_interface;
#[cfg(feature = "v8")]
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
#[cfg(feature = "v8")]
use crate::src::diagnostics::unwinder::PCIsInCodePagesClosure;
#[cfg(feature = "v8")]
use crate::src::execution::isolate;
#[cfg(feature = "v8")]
use crate::src::flags::flags::FindFlagByPointerClosure;
#[cfg(feature = "v8")]
use crate::src::flags::flags_impl::Flag;
#[cfg(feature = "v8")]
use crate::src::handles::traced_handles;
#[cfg(feature = "v8")]
use crate::src::handles::maybe_handles::MaybeDirectHandle;
#[cfg(feature = "v8")]
use crate::src::handles::traced_handles::TryFindNodeClosure;
#[cfg(feature = "v8")]
use crate::src::maglev::{maglev_cse, maglev_graph_builder, maglev_ir};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_assembler::{MaglevAssembler, ValueIsCompressed, ZoneLabelRef};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_cse::Call_3;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    BuiltinStringPrototypeCharCodeOrCodePointAtMode, CheckType, CheckValueEqualsString, CheckedInternalizedString,
    FunctionEntryStackCheck, LoadContextSlot, MigrateMapIfNeeded, RegisterSnapshot, StoreContextSlotWithWriteBarrier,
    ToNumberOrNumeric, ValueNode,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_reducer::{FlushNodesToBlockClosure, ReduceResult};
#[cfg(feature = "v8")]
use crate::src::maglev::x64::maglev_ir_x64::ReduceInterruptBudgetType;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects;
#[cfg(feature = "v8")]
use crate::src::objects::contexts::{Context, NativeContext};
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::intl_objects::NumberFormatSpan;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::JSReceiver;
#[cfg(feature = "v8")]
use crate::src::objects::js_promise::JSPromise;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Object, ObjectConversion};
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::TaggedObject;
#[cfg(feature = "v8")]
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
#[cfg(feature = "v8")]
use crate::src::objects::union::{UnionBigInt_2, UnionHeapNumberBigInt};
#[cfg(feature = "v8")]
use crate::src::parsing::scanner::AdvanceUntilClosure;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::SourcePositionTuple;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_code_generator;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::Tree;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecodes::{
    Bytecode, BytecodeOperandNamesOperandClearRegisters, BytecodeOperandNamesOperandPushRegister,
    BytecodeOperandNamesOperandSetRegister, BytecodeOperandNamesOperandSkipUntilOneOfMasked,
    BytecodeOperandNamesOperandSkipUntilOneOfMasked3, BytecodeOperandType,
    BytecodeOperandsBaseForEachOperandClosureChar, BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked3,
    BytecodeOperandsBaseForEachOperandClosure_3, BytecodeOperandsClearRegisters, BytecodeOperandsPushRegister,
    BytecodeOperandsSetRegister, Call_10, Call_11, Call_5, Call_6, Call_7, Call_9,
};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_code_generator::{Call_4, GetArgumentValuesAsTupleClosure};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_interpreter::RawMatchClosure_56;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_macro_assembler::StackCheckFlag;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
#[cfg(feature = "v8")]
use crate::src::snapshot::embedded::embedded_data::{BuiltinLookupEntry, TryLookupCodeClosure};
#[cfg(feature = "v8")]
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
#[cfg(feature = "v8")]
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug;
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::{CanonicalEquality, CanonicalType};
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::WasmDecoderClosure;
#[cfg(feature = "v8")]
use crate::src::wasm::module_decoder_impl::DecodeExportSectionClosure;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::{DebugSideTableEntry, EntryPositionLess, EntryValue};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::WasmExport;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::TagFromAddressClosure;
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneListStableSortClosure;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::FirstLessThan;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integral_constant<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

impl integral_constant<bool> {
    #[inline]
    pub unsafe fn to_bool<const V: bool>(self) -> bool { V }
}

impl integral_constant<usize> {
    #[inline]
    pub unsafe fn to_usize<const V: usize>(self) -> usize { V }
}

#[inline]
pub unsafe fn __invoke_ref_8<T: Copy, U: Copy, V: Copy, const N: usize, W: Copy, const M: i32>(
    __args: *mut T,
    __args_2: U,
) -> V
where
    T: Call<U, V, N, W, M>,
{
    <T as Call<U, V, N, W, M>>::call(__args, __args_2)
}

pub trait Invoke_2<T, U, _Args0, _Args1, const N: usize, V, const M: i32>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T) -> U;
}

#[inline]
pub unsafe fn __invoke_2<T: Copy>(__args: *mut T)
where
    T: roundtrip_command::Call,
{
    <T as roundtrip_command::Call>::call(__args);
}

pub trait Invoke_12<_Args0>: Sized {
    unsafe fn __invoke(__args: Self);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_ref<T: Copy, U: Copy>(ret: *mut T, __args: *mut U)
where
    U: selftest_command::Call<T>,
{
    <U as selftest_command::Call<T>>::call(ret, __args);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_3<T: Copy, U: Copy, const N: u16>(__args: *mut T) -> U
where
    T: selftest_selection::Call<U, N>,
{
    <T as selftest_selection::Call<U, N>>::call(__args)
}

pub trait Invoke_4<T, _Args0, const N: u16>: Sized {
    unsafe fn __invoke(__args: Self) -> T;
}

#[inline]
pub unsafe fn __invoke_ref_9<T: Copy, U: Copy>(__args: *mut T, __args_2: *mut U) -> bool
where
    T: builder::Call<U>,
{
    <T as builder::Call<U>>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ref_3<T: Copy, U: Copy, V: Copy, W: Copy>(__args: *mut T, __args_2: U, __args_3: V) -> W
where
    T: tunable::Call<U, V, W>,
{
    <T as tunable::Call<U, V, W>>::call(__args, __args_2, __args_3)
}

pub trait Invoke<
    T,
    U,
    V,
    _Args0,
    _Args1,
    _Args2,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
>: Sized
{
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U) -> V;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_ref_4<T: Copy, U: Copy>(__args: *mut T, __args_2: *mut U, __args_3: *mut U) -> bool
where
    T: fuzzer::Call<U>,
{
    <T as fuzzer::Call<U>>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_ref_5<T: Copy, _Args1: Copy, _Args2: Copy>(__args: *mut T, __args_2: _Args1, __args_3: _Args2)
where
    T: scope::Call<_Args1, _Args2>,
{
    <T as scope::Call<_Args1, _Args2>>::call(__args, __args_2, __args_3);
}

pub trait Invoke_19<_Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2);
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __invoke_builder_slot_pair_ref<T: Copy>(
    __args: *mut T,
    __args_2: *const pair<BuilderSlot, *mut Statement>,
    __args_3: *mut pair<BuilderSlot, *mut Statement>,
) -> bool
where
    T: explore::Call<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            0,
            0,
            0,
            0,
            0,
            0,
        >,
{
    <T as explore::Call<
        *const pair<BuilderSlot, *mut Statement>,
        *const pair<BuilderSlot, *mut Statement>,
        bool,
        pair<BuilderSlot, *mut Statement>,
        pair<BuilderSlot, *mut Statement>,
        0,
        0,
        0,
        0,
        0,
        0,
    >>::call(__args, __args_2, __args_3)
}

pub trait Invoke_20<T, U, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2) -> bool;
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __invoke_builder_slot_pair<T: Copy>(
    __args: *mut T,
    __args_2: *mut pair<BuilderSlot, *mut Statement>,
    __args_3: *const pair<BuilderSlot, *mut Statement>,
) -> bool
where
    T: explore::Call<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            0,
            0,
            0,
            0,
            0,
            0,
        >,
{
    <T as explore::Call<
        *const pair<BuilderSlot, *mut Statement>,
        *const pair<BuilderSlot, *mut Statement>,
        bool,
        pair<BuilderSlot, *mut Statement>,
        pair<BuilderSlot, *mut Statement>,
        0,
        0,
        0,
        0,
        0,
        0,
    >>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_17<T: Copy, U: Copy, V: Copy, W: Copy, const N: u8, const M: u8, const K: i32>(
    __args: *mut T,
    __args_2: U,
) -> V
where
    T: container_utils::Call<U, V, W, N, M, K>,
{
    <T as container_utils::Call<U, V, W, N, M, K>>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_move_5<
    _Args0: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
>(
    __args: *mut _Args0,
    __args_2: T,
    __args_3: U,
) where
    _Args0: iterator::Call<T, U, V, W, N, M, K, L>,
{
    <_Args0 as iterator::Call<T, U, V, W, N, M, K, L>>::call(__args, __args_2, __args_3);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_13<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
>(
    __args: *mut T,
    __args_2: U,
    __args_3: V,
) -> W
where
    T: explore::Call<U, V, W, X, Y, N, M, K, L, N2, N2_2>,
{
    <T as explore::Call<U, V, W, X, Y, N, M, K, L, N2, N2_2>>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_18<T: Copy, U: Copy, V: Copy>(__args: *mut T, __args_2: U)
where
    T: builtins_array_gen::Call<U, V>,
{
    <T as builtins_array_gen::Call<U, V>>::call(__args, __args_2);
}

pub trait Invoke_13<T, _Args0, _Args1, U>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T);
}

#[inline]
pub unsafe fn __invoke_ref_move<T: Copy, _Args1: Copy, U: Copy, V: Copy>(__args: *mut T, __args_2: _Args1)
where
    T: Call_2<U>,
    U: New<_Args1, V>,
{
    <T as Call_2<U>>::call(__args, <U as New<_Args1, V>>::new(__args_2));
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_js_promise<T: Copy>(
    __args: *mut T,
    __args_2: TNode<NativeContext>,
    __args_3: TNode<JSPromise>,
    __args_4: TNode<JSReceiver>,
    __args_5: *mut CodeAssemblerLabel,
) where
    T: builtins_async_iterator_gen::Call,
{
    <T as builtins_async_iterator_gen::Call>::call(__args, __args_2, __args_3, __args_4, __args_5);
}

pub trait Invoke_16<_Args1, _Args2, _Args3, _Args4, _Args0>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2, __args_4: _Args3, __args_5: _Args4);
}

#[inline]
pub unsafe fn __invoke_7<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
) where
    T: builtins_collections_gen::Call<_Args1, _Args2, _Args3>,
{
    <T as builtins_collections_gen::Call<_Args1, _Args2, _Args3>>::call(__args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_fn_function<T: Copy>(
    __args: *mut T,
    __args_2: TNode<Name>,
    __args_3: *mut function_2<TNode<Object>>,
) where
    T: builtins_internal_gen::Call_2,
{
    <T as builtins_internal_gen::Call_2>::call(
        __args,
        __args_2,
        &mut rt::scoped(function_2::<TNode<Object>>::new_move(__args_3)).0,
    );
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_js_any_not_smi_ref<T: Copy, U: Copy>(
    __args: *mut T,
    __args_2: TNode<UnionBigInt_2>,
    __args_3: TNode<UnionBigInt_2>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<U>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) where
    T: builtins_internal_gen::Call<U>,
{
    <T as builtins_internal_gen::Call<U>>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_js_any_not_smi_has_property_closure<T: Copy, U: Copy>(
    __args: *mut T,
    __args_2: TNode<UnionBigInt_2>,
    __args_3: TNode<UnionBigInt_2>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<U>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) where
    T: code_stub_assembler::Call_2<U>,
{
    <T as code_stub_assembler::Call_2<U>>::call(
        __args,
        TNode::<HeapObject>::from_t_node_js_any_not_smi(__args_2),
        TNode::<HeapObject>::from_t_node_js_any_not_smi(__args_3),
        __args_4,
        __args_5,
        __args_6,
        __args_7,
        __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_ref_ref<T: Copy, U: Copy, V: Copy>(__args: *mut T, __args_2: *mut U, __args_3: V) -> bool
where
    T: tunable::Call<*const U, V, bool>,
{
    <T as tunable::Call<*const U, V, bool>>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke<T: Copy, U: Copy, V: Copy, const N: i32, const M: usize, W: Copy>(__args: *mut T, __args_2: U)
where
    T: js_operator::Call<U, V, N, M, W>,
{
    <T as js_operator::Call<U, V, N, M, W>>::call(__args, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_8<
    _Args0: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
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
    __args: *mut _Args0,
    __args_2: T,
    __args_3: U,
    __args_4: V,
) -> W
where
    _Args0: assembler::Call<T, U, V, W, X, Y, Z, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>,
{
    <_Args0 as assembler::Call<T, U, V, W, X, Y, Z, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>>::call(
        __args, __args_2, __args_3, __args_4,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_move_7<T: Copy, _Args0: Copy, U: Copy, V: Copy>(ret: *mut T, __args: *mut _Args0, __args_2: U)
where
    _Args0: assembler::Call_2<T, U, V>,
{
    <_Args0 as assembler::Call_2<T, U, V>>::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_ref_6<T: Copy, U: Copy, V: Copy>(__args: *mut T, __args_2: U, __args_3: *mut V) -> bool
where
    T: tunable::Call<U, *const V, bool>,
{
    <T as tunable::Call<U, *const V, bool>>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_try_match_heap_object_closure<T: Copy>(
    __args: *mut MachineOptimizationReducerTryMatchHeapObjectClosure<T>,
    __args_2: OpIndex,
) -> bool {
    MachineOptimizationReducerTryMatchHeapObjectClosure::<T>::call(__args, V::<Any>::from_op_index(__args_2))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_9<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, U: Copy>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
) -> U
where
    T: phase::Call<_Args1, _Args2, _Args3, U>,
{
    <T as phase::Call<_Args1, _Args2, _Args3, U>>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_string<T: Copy>(
    __args: *mut T,
    __args_2: VariableMode,
    __args_3: Handle<String>,
    __args_4: Handle<Object>,
) where
    T: debug_interface::Call,
{
    <T as debug_interface::Call>::call(
        __args,
        __args_2,
        DirectHandle::<String>::from_handle(__args_3),
        DirectHandle::<Object>::from_handle(__args_4),
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_19<T: Copy, U: Copy, V: Copy, const N: u16>(__args: *mut T, __args_2: *mut U) -> V
where
    T: isolate::Call<U, V, N>,
{
    <T as isolate::Call<U, V, N>>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_ref_7<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: *mut T,
    __args_2: *const U,
    __args_3: V,
) -> bool
where
    T: traced_handles::Call<U, V, W>,
{
    <T as traced_handles::Call<U, V, W>>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_ref_2<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, U: Copy, const N: i32>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) -> U
where
    T: unary_op_assembler::Call<_Args1, _Args2, _Args3, _Args4, U, N>,
{
    <T as unary_op_assembler::Call<_Args1, _Args2, _Args3, _Args4, U, N>>::call(
        __args, __args_2, __args_3, __args_4, __args_5,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_move_move<_Args0: Copy, _Args1: Copy, _Args2: Copy, T: Copy, const N: u16>(
    __args: *mut _Args0,
    __args_2: *mut _Args1,
    __args_3: *mut _Args2,
) -> T
where
    _Args0: maglev_cse::Call_2<_Args1, _Args2, T, N>,
{
    <_Args0 as maglev_cse::Call_2<_Args1, _Args2, T, N>>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_instance_type<_Args0: Copy, T: Copy>(
    __args: *mut _Args0,
    __args_2: *mut CheckType,
    __args_3: *mut InstanceType,
    __args_4: *mut InstanceType,
) -> T
where
    _Args0: Call_3<T>,
{
    <_Args0 as Call_3<T>>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_ref_move_2<T: Copy, U: Copy, _Args1: Copy>(ret: *mut T, __args: *mut U, __args_2: _Args1)
where
    U: intl_objects::Call<T, _Args1>,
{
    <U as intl_objects::Call<T, _Args1>>::call(ret, __args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_advance_until_closure<T: Copy>(__args: *mut AdvanceUntilClosure<T>, __args_2: u16) -> bool
where
    T: scanner_streams_unittest::Call,
{
    AdvanceUntilClosure::<T>::call_2(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_10<
    _Args0: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
>(
    __args: *mut _Args0,
    __args_2: T,
    __args_3: U,
    __args_4: V,
) where
    _Args0: Call_6<T, U, V, N, M, K, L, N2, N2_2>,
{
    <_Args0 as Call_6<T, U, V, N, M, K, L, N2, N2_2>>::call(__args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_move<_Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: *mut _Args0,
    __args_2: T,
    __args_3: U,
    __args_4: V,
    __args_5: W,
) where
    _Args0: Call_5<T, U, V, W>,
{
    <_Args0 as Call_5<T, U, V, W>>::call(__args, __args_2, __args_3, __args_4, __args_5);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand<
    const N: u8,
    const M: u8,
    T: Copy,
    U: Copy,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
    const N2_6: i32,
>(
    __args: *mut BytecodeOperandsBaseForEachOperandClosure_3<N, M, T>,
    __args_2: integral_constant<U>,
    __args_3: integral_constant<U>,
    __args_4: integral_constant<U>,
    __args_5: integral_constant<U>,
    __args_6: integral_constant<U>,
    __args_7: integral_constant<U>,
) where
    BytecodeOperandsBaseForEachOperandClosure_3<N, M, T>:
        Call_9<U, integral_constant<U>, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>,
{
    <BytecodeOperandsBaseForEachOperandClosure_3<N, M, T> as Call_9<
        U,
        integral_constant<U>,
        K,
        L,
        N2,
        N2_2,
        N2_3,
        N2_4,
        N2_5,
        N2_6,
    >>::call(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand_for_each_operand_closure<
    const N: u8,
    const M: u8,
    T: Copy,
    U: Copy,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
>(
    __args: *mut BytecodeOperandsBaseForEachOperandClosureChar<N, M, T>,
    __args_2: integral_constant<U>,
    __args_3: integral_constant<U>,
    __args_4: integral_constant<U>,
    __args_5: integral_constant<U>,
    __args_6: integral_constant<U>,
    __args_7: integral_constant<U>,
    __args_8: integral_constant<U>,
) where
    BytecodeOperandsBaseForEachOperandClosureChar<N, M, T>:
        Call_10<U, integral_constant<U>, K, L, N2, N2_2, N2_3, N2_4, N2_5>,
{
    <BytecodeOperandsBaseForEachOperandClosureChar<N, M, T> as Call_10<
        U,
        integral_constant<U>,
        K,
        L,
        N2,
        N2_2,
        N2_3,
        N2_4,
        N2_5,
    >>::call(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_for_each_operand_closure<T: Copy>(
    __args: *mut BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked3<T>,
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
    BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked3<T>: Call_11,
{
    <BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked3<T> as Call_11>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_6<_Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __args: *mut _Args0,
    __args_2: T,
    __args_3: T,
    __args_4: T,
    __args_5: U,
    __args_6: V,
    __args_7: V,
    __args_8: V,
    __args_9: V,
    __args_10: V,
    __args_11: V,
    __args_12: W,
    __args_13: X,
) where
    _Args0: Call_7<T, U, V, W, X>,
{
    <_Args0 as Call_7<T, U, V, W, X>>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand<
    T: Copy,
    U: Copy,
    V: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
>(
    __args: *mut GetArgumentValuesAsTupleClosure<T>,
    __args_2: integral_constant<U>,
    __args_3: integral_constant<U>,
) -> tuple_2<u16, V> {
    GetArgumentValuesAsTupleClosure::<T>::call_bytecode_operand_names_operand::<U, V, N, M, K, L>(
        __args, __args_2, __args_3,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_move_6<T: Copy, _Args0: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    ret: *mut T,
    __args: *mut _Args0,
    __args_2: U,
    __args_3: V,
) where
    _Args0: regexp_code_generator::Call<T, U, V, W, X>,
{
    <_Args0 as regexp_code_generator::Call<T, U, V, W, X>>::call(ret, __args, __args_2, __args_3);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_get_argument_values_as_tuple_closure<T: Copy, U: Copy, const N: u8, const M: i32>(
    __args: *mut GetArgumentValuesAsTupleClosure<T>,
    __args_2: integral_constant<U>,
) -> tuple<*mut Label> {
    GetArgumentValuesAsTupleClosure::<T>::call_3::<U, N, M>(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_move_2<_Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    __args: *mut _Args0,
    __args_2: T,
    __args_3: U,
    __args_4: U,
    __args_5: V,
) -> W
where
    _Args0: regexp_code_generator::Call_2<T, U, V, W, X, Y, Z>,
{
    <_Args0 as regexp_code_generator::Call_2<T, U, V, W, X, Y, Z>>::call(__args, __args_2, __args_3, __args_4, __args_5)
}

pub trait Invoke_14<T, U, V, W, X, _Args0, _Args1, _Args2, _Args3, _Args4, Y, Z, T2>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U, __args_4: V, __args_5: W) -> X;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand_2<_Args0: Copy, T: Copy, U: Copy, V: Copy>(
    __args: *mut _Args0,
    __args_2: integral_constant<T>,
    __args_3: integral_constant<T>,
    __args_4: integral_constant<T>,
    __args_5: integral_constant<T>,
    __args_6: integral_constant<T>,
    __args_7: integral_constant<T>,
) -> tuple_9<i16, i16, U, i32, V, V, TupleImpl1_2<i16, i16, U, i32, V, V>>
where
    _Args0: Call_4<T, U, V, integral_constant<T>>,
{
    <_Args0 as Call_4<T, U, V, integral_constant<T>>>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand_move<
    _Args0: Copy,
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
    __args: *mut _Args0,
    __args_2: integral_constant<T>,
    __args_3: integral_constant<T>,
    __args_4: integral_constant<T>,
    __args_5: integral_constant<T>,
    __args_6: integral_constant<T>,
    __args_7: integral_constant<T>,
    __args_8: integral_constant<T>,
) -> tuple_10<i16, i16, u16, U, i32, V, V, TupleImpl0<i16, i16, u16, U, i32, V, V>>
where
    _Args0: regexp_code_generator::Call_3<T, U, V, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>,
{
    <_Args0 as regexp_code_generator::Call_3<T, U, V, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>>::call(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_2<_Args0: Copy, T: Copy>(
    __args: *mut _Args0,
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
) -> tuple_7<i16, i16, u32, u32, i32, u32, u32, u32, u32, T, T, T, TupleImplUsize<i16, u32, u32, i32, u32, T, T, T>>
where
    _Args0: regexp_code_generator::Call_5<T>,
{
    <_Args0 as regexp_code_generator::Call_5<T>>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_raw_match_closure<T: Copy>(
    __args: *mut RawMatchClosure_56<T>,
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
) -> TupleI16I32Str {
    RawMatchClosure_56::<T>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21,
    )
}

#[cfg(feature = "torque_base")]
#[inline]
pub unsafe fn __invoke_usize_ref<T: Copy>(__args: *mut T, __args_2: usize, __args_3: usize) -> bool
where
    T: implementation_visitor::Call,
{
    rt::ok!(<T as implementation_visitor::Call>::call(__args, __args_2, __args_3))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_u32_pair<T: Copy, const N: u32>(
    __args: *mut WasmDecoderClosure<T, N>,
    __args_2: pair<u32, u32>,
    __args_3: pair<u32, i32>,
) -> bool {
    WasmDecoderClosure::<T, N>::call(__args, __args_2, pair::<u32, u32>::from_pair(__args_3))
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ref_move_3<T: Copy, _Args1: Copy>(__args: *mut T, __args_2: *mut _Args1)
where
    _Args1: rt::Destroy + ConstructCopy<*mut _Args1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    T: api_wasm_unittest::Call<_Args1>,
{
    {
        rt::temp!(t, _Args1);
        <_Args1 as ConstructCopy<*mut _Args1, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            t.p(),
            __args_2,
        );
        <T as api_wasm_unittest::Call<_Args1>>::call(__args, t.live());
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ref_i8<T: Copy>(__args: *mut T, __args_2: i8) -> bool
where
    T: bytecode_generator_unittest::Call,
{
    <T as bytecode_generator_unittest::Call>::call(__args, __args_2 as u8)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ref_native_module<T: Copy, U: Copy>(__args: *mut T, __args_2: U)
where
    T: compilation_cache_unittest::Call,
    shared_ptr<NativeModule>: modules_fuzztest::New<U, false, (), (), (), false>,
{
    <T as compilation_cache_unittest::Call>::call(
        __args,
        <shared_ptr<NativeModule> as modules_fuzztest::New<U, false, (), (), (), false>>::new(__args_2),
    );
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_i32_ref<T: Copy>(__args: *mut T, __args_2: i32, __args_3: i32, __args_4: *mut bool) -> u32
where
    T: run_wasm_unittest::Call,
{
    <T as run_wasm_unittest::Call>::call(__args, __args_2 as u32, __args_3 as u32, __args_4)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_isize<T: Copy>(__args: *mut T, __args_2: isize, __args_3: isize, __args_4: *mut bool) -> usize
where
    T: run_wasm_unittest::Call_2,
{
    <T as run_wasm_unittest::Call_2>::call(__args, __args_2 as usize, __args_3 as usize, __args_4)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_move_3<
    T: Copy,
    _Args0: Copy,
    _Args1: Copy,
    _Args2: Copy,
    _Args3: Copy,
    _Args4: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
>(
    ret: *mut T,
    __args: *mut _Args0,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) where
    _Args0: aggregate_of_impl::Call_7<T, _Args1, _Args2, _Args3, _Args4, U, V, W, X>,
{
    <_Args0 as aggregate_of_impl::Call_7<T, _Args1, _Args2, _Args3, _Args4, U, V, W, X>>::call(
        ret, __args, __args_2, __args_3, __args_4, __args_5,
    );
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_11<T: Copy, _Args0: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut T,
    __args: *mut _Args0,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
) where
    _Args0: Call_8<T, _Args1, _Args2, _Args3, U, V, W>,
{
    <_Args0 as Call_8<T, _Args1, _Args2, _Args3, U, V, W>>::call(ret, __args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ref_ref_2<_Args0: Copy, T: Copy, U: Copy>(
    __args: *mut _Args0,
    __args_2: *mut T,
    __args_3: *mut T,
    __args_4: *mut T,
    __args_5: *mut T,
    __args_6: *mut T,
    __args_7: *mut T,
    __args_8: *mut T,
    __args_9: *mut T,
    __args_10: *mut T,
    __args_11: *mut T,
    __args_12: *mut T,
    __args_13: *mut T,
    __args_14: *mut T,
    __args_15: *mut T,
    __args_16: *mut T,
    __args_17: *mut T,
) -> U
where
    _Args0: Call_21<T, U>,
{
    <_Args0 as Call_21<T, U>>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_i32_optional<T: Copy>(
    __args: *mut T,
    __args_2: basic_string_view<i8, CharTraitsI8>,
    __args_3: optional<i32>,
    __args_4: *mut FuzzTestFuzzerImplInput,
) where
    T: runtime::Call,
{
    <T as runtime::Call>::call(
        __args,
        __args_2,
        __args_3,
        &mut rt::scoped(FuzzTestFuzzerImplInput::new_move(__args_4)).0,
    );
}

#[inline]
pub unsafe fn __invoke_all_of_closure<T: Copy, U: Copy, V: Copy>(__args: *mut AllOfClosure<T, U>, __args_2: V) -> bool
where
    U: container_utils::Call<V, bool, V, 0, 0, 0>,
{
    AllOfClosure::<T, U>::call_2::<V>(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_all_of_closure_op_index<T: Copy>(
    __args: *mut AllOfClosure<*const OpIndex, MachineOptimizationReducerTryMatchHeapObjectClosure<T>>,
    __args_2: OpIndex,
) -> bool {
    AllOfClosure::<*const OpIndex, MachineOptimizationReducerTryMatchHeapObjectClosure<T>>::call_op_index(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_all_of_closure_ref<T: Copy, U: Copy>(__args: *mut AllOfClosure<*mut T, U>, __args_2: T) -> bool
where
    U: Invoke_2<T, bool, *mut U, *mut T, 0, (), 0>,
{
    AllOfClosure::<*mut T, U>::call_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_find_generic_closure_ptr_ref<T: Copy, U: Copy>(
    __args: *mut FindGenericClosure<*mut *mut T, *mut U>,
    __args_2: *mut T,
) -> bool {
    FindGenericClosure::<*mut *mut T, *mut U>::call_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_find_generic_closure_ref<T: Copy>(
    __args: *mut FindGenericClosure<*mut T, T>,
    __args_2: *mut T,
) -> bool
where
    T: Eq,
{
    FindGenericClosure::<*mut T, T>::call_ref(__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_destroy_closure<const N: usize>(
    __args: *mut DestroyClosure<TraitsTuple>,
    __args_2: *mut __alt<N, tuple_2<ListVariant, ElementOfImplCorpusType>>,
) {
    DestroyClosure::<TraitsTuple>::call_alt_3::<N>(__args, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_destroy_closure_2<T: Copy>(
    __args: *mut DestroyClosure<__traits_3<Ok<T>, Err<TemporalError>>>,
    __args_2: *mut __alt<0, Ok<T>>,
) where
    T: Destroy<(), (), (), 0, 0, 0>,
{
    DestroyClosure::<__traits_3<Ok<T>, Err<TemporalError>>>::call_alt_4(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_destroy_closure_3<T: Copy, const N: usize, U: Copy>(
    __args: *mut DestroyClosure<
        __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
    >,
    __args_2: *mut __alt<N, list<tuple<U>, allocator<tuple<U>>>>,
) {
    DestroyClosure::<
        __traits<ElementOfImplCorpusType, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
    >::call_alt::<N, U>(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_destroy_closure_4<T: Copy, const N: usize, U: Copy>(
    __args: *mut DestroyClosure<T>,
    __args_2: *mut __alt<N, vector<U, allocator<U>>>,
) where
    U: Destroy<(), (), (), 0, 0, 0>,
{
    DestroyClosure::<T>::call_alt_2::<N, U>(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_generic_construct_closure_alt<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: *mut CtorGenericConstructClosure<
        __traits_2<T, U, V>,
        *const __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        __base<1, T, U, V, W>,
    >,
    __args_2: *const __alt<2, V>,
) where
    W: variant::New<2, *const V, *const V>,
{
    CtorGenericConstructClosure::<
        __traits_2<T, U, V>,
        *const __copy_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        __base<1, T, U, V, W>,
    >::call_alt_6(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_generic_construct_closure_alt_move<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: *mut CtorGenericConstructClosure<
        __traits_2<T, U, V>,
        __move_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        __base<1, T, U, V, W>,
    >,
    __args_2: *mut __alt<1, U>,
) where
    W: variant::New<1, *mut U, U>,
{
    CtorGenericConstructClosure::<
        __traits_2<T, U, V>,
        __move_constructor<__traits_2<T, U, V>, __base<1, T, U, V, W>>,
        __base<1, T, U, V, W>,
    >::call_alt_move_6(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_14<T: Copy, U: Copy, V: Copy>(
    __args: Option<unsafe fn(T, U) -> V>,
    __args_2: T,
    __args_3: U,
) -> V {
    rt::known(__args)(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref<T: Copy>(__args: Option<unsafe fn(T) -> bool>, __args_2: T) -> bool {
    rt::known(__args)(__args_2)
}

#[cfg(feature = "v8")]
pub trait Invoke_10<T, _Args2>: Sized {
    unsafe fn __invoke(__args: *mut rt::MemberFn, __args_2: *const CanonicalEquality, __args_3: T, __args_4: T)
    -> bool;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_4<_Args0: Copy, T: Copy, U: Copy>(__args: _Args0) -> T
where
    U: api::Call<_Args0, T>,
{
    <U as api::Call<_Args0, T>>::call(__args)
}

#[inline]
pub unsafe fn __invoke_move_4<T: Copy, _Args1: Copy, _Args2: Copy>(__args: *const T, __args_2: _Args1, __args_3: _Args2)
where
    T: wasm_wrappers::Call<_Args1, _Args2>,
{
    <T as wasm_wrappers::Call<_Args1, _Args2>>::call(__args, __args_2, __args_3);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_20<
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
>(
    __args: _Args0,
    __args_2: T,
) -> U
where
    V: maglev_graph_builder::Call<_Args0, T, U, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>,
{
    <V as maglev_graph_builder::Call<_Args0, T, U, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>>::call(
        __args, __args_2,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_value_node<T: Copy, U: Copy>(
    ret: *mut T,
    __args: *const U,
    __args_2: JSFunctionRef,
    __args_3: *mut ValueNode,
    __args_4: *mut ValueNode,
    __args_5: *mut ValueNode,
    __args_6: *mut ValueNode,
    __args_7: *mut ValueNode,
    __args_8: *mut ValueNode,
) where
    U: maglev_graph_builder::Call_7<T>,
{
    <U as maglev_graph_builder::Call_7<T>>::call(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_15<_Args0: Copy, T: Copy, U: Copy, V: Copy>(__args: _Args0, __args_2: T, __args_3: T) -> U
where
    V: maglev_graph_builder::Call_3<_Args0, T, U>,
{
    <V as maglev_graph_builder::Call_3<_Args0, T, U>>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ref_ref_ref<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: *mut T,
    __args_2: U,
    __args_3: V,
    __args_4: V,
) -> W
where
    T: register_absl_fuzzing_mocks::Call<U, V, W>,
{
    <T as register_absl_fuzzing_mocks::Call<U, V, W>>::call(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_member<T: Copy, U: Copy>(
    __args: *mut __bind_front_t<*const CanonicalEquality>,
    __args_2: T,
    __args_3: T,
) -> bool
where
    *mut rt::MemberFn: Invoke_10<T, *const U>,
{
    __perfect_forward_impl::<*const CanonicalEquality>::call_with_args::<T, U>(
        __args as *mut __perfect_forward_impl<*const CanonicalEquality>,
        __args_2,
        __args_3,
    )
}

pub trait Invoke_8<T, _Args1>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: T) -> bool;
}

pub trait Invoke_15: Sized {
    unsafe fn __invoke(__args: Self, __args_2: *const basic_string<i8>, __args_3: *const basic_string<i8>) -> bool;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_equal_to(__args: __equal_to, __args_2: i8, __args_3: i8) -> bool {
    __args.call_i8_i8(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_equal_to_2(__args: __equal_to, __args_2: i32, __args_3: i32) -> bool {
    __args.call_i32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_pair<T: Copy, U: Copy, V: Copy>(__args: __equal_to, __args_2: T, __args_3: T) -> bool
where
    T: utility::Eq<U, V>,
{
    __args.call_pair::<T, U, V>(__args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_equal_to_3(__args: __equal_to, __args_2: u8, __args_3: u8) -> bool {
    __args.call_u8_u8(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_equal_to_4(__args: __equal_to, __args_2: usize, __args_3: usize) -> bool {
    __args.call_usize(__args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_equal_to_5<T: Copy>(__args: __equal_to, __args_2: *const T, __args_3: *const T) -> bool
where
    T: wasm_debug::Eq,
{
    __args.call::<T>(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_ptr_ptr<T: Copy>(__args: __equal_to, __args_2: *mut T, __args_3: *mut T) -> bool {
    __args.call_ptr::<T>(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_identity<T: Copy>(__args: __identity, __args_2: T) -> T { __args.call::<T>(__args_2) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_i32_void(__args: LessVoid, __args_2: i32, __args_3: i32) -> bool {
    __args.call_i32_i32(__args_2, __args_3)
}

pub trait Invoke_5<T, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: LessVoid, __args_2: T, __args_3: T) -> bool;
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_void(__args: LessVoid, __args_2: pair<usize, i32>, __args_3: pair<usize, i32>) -> bool {
    __args.call_pair::<pair<usize, i32>, usize, i32>(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_u32(__args: LessVoid, __args_2: u32, __args_3: u32) -> bool {
    __args.call_u32_u32(__args_2, __args_3)
}

pub trait Invoke_3<T, U, _Args0, _Args1, _Args2>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U) -> bool;
}

#[inline]
pub unsafe fn __invoke_ptr_ptr_ref<T: Copy>(__args: LessVoid, __args_2: *mut T, __args_3: *const T) -> bool {
    __args.call_ptr::<T>(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_ptr_2<T: Copy>(__args: LessVoid, __args_2: *mut T, __args_3: *mut T) -> bool {
    __args.call_ptr_2::<T>(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_formatted_string_part_i8<T: Copy, const N: usize, const M: usize, U: Copy, const K: usize>(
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
pub unsafe fn __invoke_fn_2<T: Copy, const N: usize, U: Copy>(
    __args: Option<unsafe fn(T) -> array<i8, N>>,
    __args_2: U,
) -> array<i8, N> {
    rt::known(__args)(rt::same_bytes(__args_2))
}

#[inline]
pub unsafe fn __invoke_5<T: Copy>(__args: Option<unsafe fn() -> T>) -> T { rt::known(__args)() }

#[inline]
pub unsafe fn __invoke_16<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    __args: Option<unsafe fn(T, U) -> V>,
    __args_2: W,
    __args_3: X,
) -> V {
    rt::known(__args)(rt::same_bytes(__args_2), rt::same_bytes(__args_3))
}

#[inline]
pub unsafe fn __invoke_formatted_string_part_formatted_string_part<
    T: Copy,
    const N: usize,
    U: Copy,
    V: Copy,
    W: Copy,
>(
    __args: Option<unsafe fn(T, usize, usize) -> array<i8, N>>,
    __args_2: U,
    __args_3: V,
    __args_4: W,
) -> array<i8, N> {
    rt::known(__args)(rt::same_bytes(__args_2), rt::same_bytes(__args_3), rt::same_bytes(__args_4))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_usize_formatted_string_part<T: Copy, const N: usize, const M: usize, const K: usize>(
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
pub unsafe fn __invoke_identity_2<_Args1: Copy>(__args: identity, __args_2: _Args1) -> _Args1 {
    __args.call::<_Args1>(__args_2)
}

#[inline]
pub unsafe fn __invoke_i32_less(__args: RangesLess, __args_2: i32, __args_3: i32) -> bool {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_impl_ignore_args_ref<T: Copy, U: Copy, _Args2: Copy>(
    __args: *mut IgnoreArgs<ReturnActionImpl<T, U>>,
    __args_2: *mut *mut Isolate,
    __args_3: *mut _Args2,
) -> U {
    IgnoreArgs::<ReturnActionImpl<T, U>>::call::<_Args2>(__args, __args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_body_closure_2<T: Copy, U: Copy>(
    __args: OnceActionStdFunctionAdaptor<T>,
    __args_2: *mut Isolate,
) -> U
where
    T: value_serializer_unittest::Call_2<U>,
{
    __args.call::<U>(__args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_body_closure<T: Copy, _Args2: Copy, U: Copy>(
    __args: OnceActionStdFunctionAdaptor<T>,
    __args_2: *mut Isolate,
    __args_3: _Args2,
) -> U
where
    T: value_serializer_unittest::Call_3<_Args2, U>,
{
    __args.call_2::<_Args2, U>(__args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_action_adaptor_2<T: Copy, U: Copy>(
    __args: TypedExpectationActionAdaptor<function_3<*mut T, U>>,
    __args_2: *mut T,
) -> U {
    __args.call(__args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_action_adaptor<T: Copy, U: Copy, _Args2: Copy>(
    __args: TypedExpectationActionAdaptor<function_4<*mut Isolate, T, U>>,
    __args_2: *mut Isolate,
    __args_3: _Args2,
) -> U
where
    OnceAction<function_4<*mut Isolate, T, U>>: gmock_actions::Call<_Args2, U>,
{
    __args.call_isolate::<_Args2>(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_live_range_ordering(
    __args: LiveRangeOrdering,
    __args_2: *mut LiveRange,
    __args_3: *mut LiveRange,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_u8_span_pair_ref<T: Copy>(
    __args: *mut FirstLessThan<T>,
    __args_2: *const pair<span<u8, *const u8>, T>,
    __args_3: *mut pair<span<u8, *const u8>, T>,
) -> bool {
    FirstLessThan::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_u8_span_pair<T: Copy>(
    __args: *mut FirstLessThan<T>,
    __args_2: *mut pair<span<u8, *const u8>, T>,
    __args_3: *const pair<span<u8, *const u8>, T>,
) -> bool {
    FirstLessThan::<T>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref_2<T: Copy>(__args: Option<unsafe fn(*mut T)>, __args_2: *mut T) {
    rt::known(__args)(__args_2);
}

#[inline]
pub unsafe fn __invoke_12<T: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy>(
    __args: Option<unsafe fn(*mut T, _Args2, _Args3, _Args4)>,
    __args_2: *mut T,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) {
    rt::known(__args)(__args_2, __args_3, __args_4, __args_5);
}

#[cfg(feature = "v8")]
pub trait Invoke_6<_Args2, _Args3, _Args4, _Args5, _Args6, _Args0>: Sized {
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: _Args2,
        __args_4: _Args3,
        __args_5: _Args4,
        __args_6: _Args5,
        __args_7: _Args6,
    );
}

#[cfg(feature = "v8")]
pub trait Invoke_17<_Args4, _Args5, _Args6, _Args8, _Args0>: Sized {
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: Register,
        __args_4: Register,
        __args_5: _Args4,
        __args_6: _Args5,
        __args_7: _Args6,
        __args_8: ZoneLabelRef,
        __args_9: _Args8,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_register_register<T: Copy, U: Copy, V: Copy, _Args2: Copy, _Args5: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, T, u8, u8, U, *mut V)>,
    __args_2: *mut MaglevAssembler,
    __args_3: _Args2,
    __args_4: Register,
    __args_5: Register,
    __args_6: _Args5,
    __args_7: *mut V,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        __args_7,
    );
}

#[cfg(feature = "v8")]
pub trait Invoke_7<_Args2, _Args3, _Args4, _Args5, _Args0>: Sized {
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: _Args2,
        __args_4: _Args3,
        __args_5: _Args4,
        __args_6: _Args5,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_register<T: Copy, U: Copy, _Args5: Copy, _Args2: Copy, _Args4: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, T, u8, U, _Args5)>,
    __args_2: *mut MaglevAssembler,
    __args_3: _Args2,
    __args_4: Register,
    __args_5: _Args4,
    __args_6: _Args5,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), rt::same_bytes(__args_5), __args_6);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_register_zone_label_ref<_Args2: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: _Args2,
    __args_4: Register,
    __args_5: ZoneLabelRef,
    __args_6: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
    );
}

#[cfg(feature = "v8")]
pub trait Invoke_18<_Args2, _Args3, _Args0>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: _Args2, __args_4: _Args3);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_fn<T: Copy, U: Copy, V: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, T, U, V)>,
    __args_2: *mut MaglevAssembler,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), rt::same_bytes(__args_5));
}

#[cfg(feature = "v8")]
pub trait Invoke_9<_Args2, _Args3, _Args4, _Args0>: Sized {
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: _Args2,
        __args_4: _Args3,
        __args_5: _Args4,
    );
}

#[cfg(feature = "v8")]
pub trait Invoke_11<_Args2, _Args3, _Args4, _Args6, _Args7, _Args0>: Sized {
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: _Args2,
        __args_4: _Args3,
        __args_5: _Args4,
        __args_6: Register,
        __args_7: _Args6,
        __args_8: _Args7,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_ptr_maglev_assembler<T: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, *mut T)>,
    __args_2: *mut MaglevAssembler,
    __args_3: *mut T,
) {
    rt::known(__args)(__args_2, __args_3);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_zone_label_ref_register<T: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut T)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: *mut T,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), __args_5);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_zone_label_ref_ptr<T: Copy, U: Copy, _Args6: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut T, u8, u8, U)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: *mut T,
    __args_5: Register,
    __args_6: Register,
    __args_7: _Args6,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        __args_4,
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_ptr<T: Copy>(__args: *mut rt::MemberFn, __args_2: *mut T) {
    (*__args).get::<unsafe fn(*mut T), _>(__args_2)((*__args).adjust(__args_2));
}

impl<U: Copy, V: Copy, T: Copy, W: Copy, const N: usize, W_2: Copy, const M: i32> Invoke_2<U, V, *mut T, W, N, W_2, M>
    for *mut T
where
    T: Call<U, V, N, W_2, M>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: U) -> V { __invoke_ref_8::<T, U, V, N, W_2, M>(__args, __args_2) }
}

impl<T: Copy, T_2: Copy> Invoke_12<T> for *mut T_2
where
    T_2: roundtrip_command::Call,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) { __invoke_2::<T_2>(__args) }
}

#[cfg(feature = "v8")]
impl<U: Copy, T: Copy, T_2: Copy, const N: u16> Invoke_4<U, T, N> for *mut T_2
where
    T_2: selftest_selection::Call<U, N>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> U { __invoke_3::<T_2, U, N>(__args) }
}

impl<T: Copy, U: Copy> Invoke<u32, T, bool, *mut U, *const u32, *mut T, 0, 0, 0, 0, 0, 0> for *mut U
where
    U: tunable::Call<u32, T, bool>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u32, __args_3: T) -> bool {
        __invoke_ref_3::<U, u32, T, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "redline")]
impl Invoke<u32, u32, bool, *mut OnAddedClosure, *mut u32, *const u32, 0, 0, 0, 0, 0, 0> for *mut OnAddedClosure {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u32, __args_3: u32) -> bool {
        __invoke_ref_3::<OnAddedClosure, u32, u32, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke<CaseInfo, CaseInfo, bool, *mut CasesSortedByValueClosure, *const CaseInfo, *mut CaseInfo, 0, 0, 0, 0, 0, 0>
    for *mut CasesSortedByValueClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: CaseInfo, __args_3: CaseInfo) -> bool {
        __invoke_ref_3::<CasesSortedByValueClosure, CaseInfo, CaseInfo, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke<CaseInfo, CaseInfo, bool, *mut CasesSortedByValueClosure, *mut CaseInfo, *const CaseInfo, 0, 0, 0, 0, 0, 0>
    for *mut CasesSortedByValueClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: CaseInfo, __args_3: CaseInfo) -> bool {
        __invoke_ref_3::<CasesSortedByValueClosure, CaseInfo, CaseInfo, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> Invoke<UseInterval, LifetimePosition, bool, *mut T, U, *const LifetimePosition, 0, 0, 0, 0, 0, 0>
    for *mut T
where
    T: tunable::Call<UseInterval, LifetimePosition, bool>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: UseInterval, __args_3: LifetimePosition) -> bool {
        __invoke_ref_3::<T, UseInterval, LifetimePosition, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        *mut UsePosition,
        LifetimePosition,
        bool,
        *mut NextUsePositionClosure,
        *const *mut UsePosition,
        *const LifetimePosition,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut NextUsePositionClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut UsePosition, __args_3: LifetimePosition) -> bool {
        __invoke_ref_3::<NextUsePositionClosure, *mut UsePosition, LifetimePosition, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        LifetimePosition,
        UseInterval,
        bool,
        *mut LiveRangeSplitAtClosure,
        *const LifetimePosition,
        *mut UseInterval,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut LiveRangeSplitAtClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: LifetimePosition, __args_3: UseInterval) -> bool {
        __invoke_ref_3::<LiveRangeSplitAtClosure, LifetimePosition, UseInterval, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> Invoke<SwitchOpCase, SwitchOpCase, bool, *mut T, U, *mut SwitchOpCase, 0, 0, 0, 0, 0, 0>
    for *mut T
where
    T: tunable::Call<SwitchOpCase, SwitchOpCase, bool>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: SwitchOpCase, __args_3: SwitchOpCase) -> bool {
        __invoke_ref_3::<T, SwitchOpCase, SwitchOpCase, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        SwitchOpCase,
        SwitchOpCase,
        bool,
        *mut IfElseCascadeToSwitchReducerReduceInputGraphBranchClosure,
        *mut SwitchOpCase,
        *const SwitchOpCase,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut IfElseCascadeToSwitchReducerReduceInputGraphBranchClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: SwitchOpCase, __args_3: SwitchOpCase) -> bool {
        __invoke_ref_3::<IfElseCascadeToSwitchReducerReduceInputGraphBranchClosure, SwitchOpCase, SwitchOpCase, bool>(
            __args, __args_2, __args_3,
        )
    }
}

impl<T: Copy> Invoke<f64, f64, f64, *mut T, f64, f64, 0, 0, 0, 0, 0, 0> for *mut T
where
    T: tunable::Call<f64, f64, f64>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: f64, __args_3: f64) -> f64 {
        __invoke_ref_3::<T, f64, f64, f64>(__args, __args_2, __args_3)
    }
}

impl<T: Copy> Invoke<f32, f32, f32, *mut T, f32, f32, 0, 0, 0, 0, 0, 0> for *mut T
where
    T: tunable::Call<f32, f32, f32>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: f32, __args_3: f32) -> f32 {
        __invoke_ref_3::<T, f32, f32, f32>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        MemoryRange,
        MemoryRange,
        bool,
        *mut PCIsInCodePagesClosure,
        *const MemoryRange,
        *const MemoryRange,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut PCIsInCodePagesClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: MemoryRange, __args_3: MemoryRange) -> bool {
        __invoke_ref_3::<PCIsInCodePagesClosure, MemoryRange, MemoryRange, bool>(__args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy> Invoke<*const T, i32, bool, *mut U, *const V, *const i32, 0, 0, 0, 0, 0, 0> for *mut U
where
    U: tunable::Call<*const T, i32, bool>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const T, __args_3: i32) -> bool {
        __invoke_ref_3::<U, *const T, i32, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "builtins")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> Invoke<T, TNode<U>, V, *mut W, T, TNode<U>, 0, 0, 0, 0, 0, 0> for *mut W
where
    W: tunable::Call<T, TNode<U>, V>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: TNode<U>) -> V {
        __invoke_ref_3::<W, T, TNode<U>, V>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        u32,
        BuiltinLookupEntry,
        bool,
        *mut TryLookupCodeClosure,
        *const u32,
        *const BuiltinLookupEntry,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut TryLookupCodeClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u32, __args_3: BuiltinLookupEntry) -> bool {
        __invoke_ref_3::<TryLookupCodeClosure, u32, BuiltinLookupEntry, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "torque_base")]
impl
    Invoke<
        *const ExternMacro,
        *const ExternMacro,
        bool,
        *mut NameOverloadsClosure,
        *mut *const ExternMacro,
        *const *const ExternMacro,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut NameOverloadsClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const ExternMacro, __args_3: *const ExternMacro) -> bool {
        __invoke_ref_3::<NameOverloadsClosure, *const ExternMacro, *const ExternMacro, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "torque_base")]
impl
    Invoke<
        *const ExternMacro,
        *const ExternMacro,
        bool,
        *mut NameOverloadsClosure,
        *const *const ExternMacro,
        *mut *const ExternMacro,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut NameOverloadsClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const ExternMacro, __args_3: *const ExternMacro) -> bool {
        __invoke_ref_3::<NameOverloadsClosure, *const ExternMacro, *const ExternMacro, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        WasmExport,
        WasmExport,
        bool,
        *mut DecodeExportSectionClosure,
        *const WasmExport,
        *mut WasmExport,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut DecodeExportSectionClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: WasmExport, __args_3: WasmExport) -> bool {
        __invoke_ref_3::<DecodeExportSectionClosure, WasmExport, WasmExport, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        WasmExport,
        WasmExport,
        bool,
        *mut DecodeExportSectionClosure,
        *mut WasmExport,
        *const WasmExport,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut DecodeExportSectionClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: WasmExport, __args_3: WasmExport) -> bool {
        __invoke_ref_3::<DecodeExportSectionClosure, WasmExport, WasmExport, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke<u32, usize, bool, *mut TagFromAddressClosure, *const u32, *const usize, 0, 0, 0, 0, 0, 0>
    for *mut TagFromAddressClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u32, __args_3: usize) -> bool {
        __invoke_ref_3::<TagFromAddressClosure, u32, usize, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "cctest")]
impl<T: Copy, U: Copy>
    Invoke<*mut isolate::Isolate, i32, Handle<T>, *mut U, *mut isolate::Isolate, i32, 0, 0, 0, 0, 0, 0> for *mut U
where
    U: tunable::Call<*mut isolate::Isolate, i32, Handle<T>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut isolate::Isolate, __args_3: i32) -> Handle<T> {
        __invoke_ref_3::<U, *mut isolate::Isolate, i32, Handle<T>>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "tests")]
impl<T: Copy>
    Invoke<
        *const Node,
        *const ObservableNodeState,
        NodeObserverObservation,
        *mut T,
        *const Node,
        *const ObservableNodeState,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut T
where
    T: tunable::Call<*const Node, *const ObservableNodeState, NodeObserverObservation>,
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *const Node,
        __args_3: *const ObservableNodeState,
    ) -> NodeObserverObservation {
        __invoke_ref_3::<T, *const Node, *const ObservableNodeState, NodeObserverObservation>(
            __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "unittests")]
impl
    Invoke<
        *const i8,
        CrashKeySize,
        *mut rt::c_void,
        *mut IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure,
        *const i8,
        CrashKeySize,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const i8, __args_3: CrashKeySize) -> *mut rt::c_void {
        __invoke_ref_3::<
            IsolateTestDeprecatedIsolateCrashKeyStringCallbacksTestTestBodyClosure,
            *const i8,
            CrashKeySize,
            *mut rt::c_void,
        >(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Invoke<Type, Type, Type, *mut T, Type, Type, 0, 0, 0, 0, 0, 0> for *mut T
where
    T: tunable::Call<Type, Type, Type>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Type, __args_3: Type) -> Type {
        __invoke_ref_3::<T, Type, Type, Type>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    Invoke<
        *mut Isolate,
        Local<v8_object::Object>,
        Maybe<bool>,
        *mut T,
        *mut Isolate,
        Local<v8_object::Object>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut T
where
    T: tunable::Call<*mut Isolate, Local<v8_object::Object>, Maybe<bool>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut Isolate, __args_3: Local<v8_object::Object>) -> Maybe<bool> {
        __invoke_ref_3::<T, *mut Isolate, Local<v8_object::Object>, Maybe<bool>>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "benchmarks")]
impl Invoke<i8, i8, bool, *mut GetCPUCyclesPerSecondClosure, *const i8, *const i8, 0, 0, 0, 0, 0, 0>
    for *mut GetCPUCyclesPerSecondClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i8, __args_3: i8) -> bool {
        __invoke_ref_3::<GetCPUCyclesPerSecondClosure, i8, i8, bool>(__args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    Invoke<*const T, span<U, *const U>, bool, *mut V, *const T, *const span<U, *const U>, 0, 0, 0, 0, 0, 0> for *mut V
where
    V: tunable::Call<*const T, span<U, *const U>, bool>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const T, __args_3: span<U, *const U>) -> bool {
        __invoke_ref_3::<V, *const T, span<U, *const U>, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> Invoke<*mut T, *mut T, bool, *mut U, V, *mut W, 0, 0, 0, 0, 0, 0> for *mut U
where
    U: fuzzer::Call<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut T, __args_3: *mut T) -> bool {
        __invoke_ref_4::<U, T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "testing")]
impl
    Invoke<
        *mut TestInfo,
        *mut TestInfo,
        bool,
        *mut TestSuiteRunClosure,
        *mut *mut TestInfo,
        *const *mut TestInfo,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut TestSuiteRunClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut TestInfo, __args_3: *mut TestInfo) -> bool {
        __invoke_ref_4::<TestSuiteRunClosure, TestInfo>(__args, __args_2, __args_3)
    }
}

impl<_Args1: Copy, _Args2: Copy, T: Copy> Invoke_19<_Args1, _Args2> for *mut T
where
    T: scope::Call<_Args1, _Args2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2) {
        __invoke_ref_5::<T, _Args1, _Args2>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "redline")]
impl<T: Copy>
    Invoke_20<
        BuilderSlot,
        *mut Statement,
        *const pair<BuilderSlot, *mut Statement>,
        *mut pair<BuilderSlot, *mut Statement>,
    > for *mut T
where
    T: explore::Call<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            0,
            0,
            0,
            0,
            0,
            0,
        >,
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *const pair<BuilderSlot, *mut Statement>,
        __args_3: *mut pair<BuilderSlot, *mut Statement>,
    ) -> bool {
        __invoke_builder_slot_pair_ref::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "redline")]
impl
    Invoke<
        *mut pair<BuilderSlot, *mut Statement>,
        *const pair<BuilderSlot, *mut Statement>,
        bool,
        *mut ExploreMutatorMutateClosure,
        *mut pair<BuilderSlot, *mut Statement>,
        *const pair<BuilderSlot, *mut Statement>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut ExploreMutatorMutateClosure
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut pair<BuilderSlot, *mut Statement>,
        __args_3: *const pair<BuilderSlot, *mut Statement>,
    ) -> bool {
        __invoke_builder_slot_pair::<ExploreMutatorMutateClosure>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "redline")]
impl
    Invoke<
        *mut pair<BuilderSlot, *mut Statement>,
        *const pair<BuilderSlot, *mut Statement>,
        bool,
        *mut ProbingMutatorMutateClosure_2,
        *mut pair<BuilderSlot, *mut Statement>,
        *const pair<BuilderSlot, *mut Statement>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut ProbingMutatorMutateClosure_2
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut pair<BuilderSlot, *mut Statement>,
        __args_3: *const pair<BuilderSlot, *mut Statement>,
    ) -> bool {
        __invoke_builder_slot_pair::<ProbingMutatorMutateClosure_2>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        *const TreeConstIteratorBlock,
        *mut *mut Block,
        tuple_2<*const *const Block, *mut *mut Block>,
        TupleIteratorDerefClosure<TreeConstIteratorBlock, *mut *mut Block>,
        *const TreeConstIteratorBlock,
        *const *mut *mut Block,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut TupleIteratorDerefClosure<TreeConstIteratorBlock, *mut *mut Block>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *const TreeConstIteratorBlock,
        __args_3: *mut *mut Block,
    ) -> tuple_2<*const *const Block, *mut *mut Block> {
        __invoke_13::<
            TupleIteratorDerefClosure<TreeConstIteratorBlock, *mut *mut Block>,
            *const TreeConstIteratorBlock,
            *mut *mut Block,
            tuple_2<*const *const Block, *mut *mut Block>,
            TreeConstIteratorBlock,
            *mut *mut Block,
            0,
            0,
            0,
            0,
            0,
            0,
        >(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        *const MapRef,
        *const OptionalRef<ObjectRef>,
        TupleOptionalObjectRef,
        TupleIteratorDerefClosureMapRef,
        *const *const MapRef,
        *const *const OptionalRef<ObjectRef>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut TupleIteratorDerefClosureMapRef
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *const MapRef,
        __args_3: *const OptionalRef<ObjectRef>,
    ) -> TupleOptionalObjectRef {
        __invoke_13::<
            TupleIteratorDerefClosureMapRef,
            *const MapRef,
            *const OptionalRef<ObjectRef>,
            TupleOptionalObjectRef,
            *const MapRef,
            *const OptionalRef<ObjectRef>,
            0,
            0,
            0,
            0,
            0,
            0,
        >(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Invoke<
        *const ConstOrVWord32,
        *const ConstOrVWord32,
        TupleWord32VWord32,
        ResolveAllClosure<T, tuple_2<ConstOrVWord32, ConstOrVWord32>>,
        *const ConstOrVWord32,
        *const ConstOrVWord32,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut ResolveAllClosure<T, tuple_2<ConstOrVWord32, ConstOrVWord32>>
where
    ResolveAllClosure<T, tuple_2<ConstOrVWord32, ConstOrVWord32>>: explore::Call<
            *const ConstOrVWord32,
            *const ConstOrVWord32,
            TupleWord32VWord32,
            ConstOrVWord32,
            ConstOrVWord32,
            0,
            0,
            0,
            0,
            0,
            0,
        >,
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *const ConstOrVWord32,
        __args_3: *const ConstOrVWord32,
    ) -> TupleWord32VWord32 {
        __invoke_13::<
            ResolveAllClosure<T, tuple_2<ConstOrVWord32, ConstOrVWord32>>,
            *const ConstOrVWord32,
            *const ConstOrVWord32,
            TupleWord32VWord32,
            ConstOrVWord32,
            ConstOrVWord32,
            0,
            0,
            0,
            0,
            0,
            0,
        >(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Invoke<
        pair<i32, *mut maglev_ir::Node>,
        pair<i32, *mut maglev_ir::Node>,
        bool,
        *mut FlushNodesToBlockClosure<T>,
        *const pair<i32, *mut maglev_ir::Node>,
        *mut pair<i32, *mut maglev_ir::Node>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut FlushNodesToBlockClosure<T>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: pair<i32, *mut maglev_ir::Node>,
        __args_3: pair<i32, *mut maglev_ir::Node>,
    ) -> bool {
        __invoke_13::<
            FlushNodesToBlockClosure<T>,
            pair<i32, *mut maglev_ir::Node>,
            pair<i32, *mut maglev_ir::Node>,
            bool,
            pair<i32, *mut maglev_ir::Node>,
            pair<i32, *mut maglev_ir::Node>,
            0,
            0,
            0,
            0,
            0,
            0,
        >(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Invoke<
        pair<i32, *mut maglev_ir::Node>,
        pair<i32, *mut maglev_ir::Node>,
        bool,
        *mut FlushNodesToBlockClosure<T>,
        *mut pair<i32, *mut maglev_ir::Node>,
        *const pair<i32, *mut maglev_ir::Node>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut FlushNodesToBlockClosure<T>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: pair<i32, *mut maglev_ir::Node>,
        __args_3: pair<i32, *mut maglev_ir::Node>,
    ) -> bool {
        __invoke_13::<
            FlushNodesToBlockClosure<T>,
            pair<i32, *mut maglev_ir::Node>,
            pair<i32, *mut maglev_ir::Node>,
            bool,
            pair<i32, *mut maglev_ir::Node>,
            pair<i32, *mut maglev_ir::Node>,
            0,
            0,
            0,
            0,
            0,
            0,
        >(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, const N: u8, const M: u8, const K: i32, const L: i32, const N2: i32, const N2_2: i32>
    Invoke<
        integral_constant<T>,
        integral_constant<T>,
        tuple_2<U, *mut Label>,
        GetArgumentValuesAsTupleClosure<V>,
        *const integral_constant<T>,
        *const integral_constant<T>,
        N,
        M,
        K,
        L,
        N2,
        N2_2,
    > for *mut GetArgumentValuesAsTupleClosure<V>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<T>,
        __args_3: integral_constant<T>,
    ) -> tuple_2<U, *mut Label> {
        __invoke_13::<
            GetArgumentValuesAsTupleClosure<V>,
            integral_constant<T>,
            integral_constant<T>,
            tuple_2<U, *mut Label>,
            integral_constant<T>,
            integral_constant<T>,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
        >(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    Invoke<
        integral_constant<T>,
        integral_constant<T>,
        tuple_2<U, V>,
        W,
        integral_constant<T>,
        integral_constant<T>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut W
where
    W: explore::Call<
            integral_constant<T>,
            integral_constant<T>,
            tuple_2<U, V>,
            integral_constant<T>,
            integral_constant<T>,
            0,
            0,
            0,
            0,
            0,
            0,
        >,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: integral_constant<T>, __args_3: integral_constant<T>) -> tuple_2<U, V> {
        __invoke_13::<
            W,
            integral_constant<T>,
            integral_constant<T>,
            tuple_2<U, V>,
            integral_constant<T>,
            integral_constant<T>,
            0,
            0,
            0,
            0,
            0,
            0,
        >(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    Invoke<
        *mut ArbitraryImpl<u8>,
        *mut ElementOfImpl<EdgeKind>,
        tuple_2<u8, ElementOfImplCorpusType>,
        AggregateOfImplInitClosureU8,
        *mut ArbitraryImpl<u8>,
        *mut ElementOfImpl<EdgeKind>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut AggregateOfImplInitClosureU8
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut ArbitraryImpl<u8>,
        __args_3: *mut ElementOfImpl<EdgeKind>,
    ) -> tuple_2<u8, ElementOfImplCorpusType> {
        __invoke_13::<
            AggregateOfImplInitClosureU8,
            *mut ArbitraryImpl<u8>,
            *mut ElementOfImpl<EdgeKind>,
            tuple_2<u8, ElementOfImplCorpusType>,
            ArbitraryImpl<u8>,
            ElementOfImpl<EdgeKind>,
            0,
            0,
            0,
            0,
            0,
            0,
        >(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    Invoke<
        *mut ElementOfImpl<DriverActionKind>,
        *mut ArbitraryImpl<u8>,
        tuple_2<ElementOfImplCorpusType, u8>,
        AggregateOfImplInitClosureDriverActionKind,
        *mut ElementOfImpl<DriverActionKind>,
        *mut ArbitraryImpl<u8>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut AggregateOfImplInitClosureDriverActionKind
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut ElementOfImpl<DriverActionKind>,
        __args_3: *mut ArbitraryImpl<u8>,
    ) -> tuple_2<ElementOfImplCorpusType, u8> {
        __invoke_13::<
            AggregateOfImplInitClosureDriverActionKind,
            *mut ElementOfImpl<DriverActionKind>,
            *mut ArbitraryImpl<u8>,
            tuple_2<ElementOfImplCorpusType, u8>,
            ElementOfImpl<DriverActionKind>,
            ArbitraryImpl<u8>,
            0,
            0,
            0,
            0,
            0,
            0,
        >(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke<isize, isize, bool, *mut MaxElementCallClosure, *mut isize, *mut isize, 0, 0, 0, 0, 0, 0>
    for *mut MaxElementCallClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: isize, __args_3: isize) -> bool {
        __invoke_13::<MaxElementCallClosure, isize, isize, bool, *mut isize, *mut isize, 0, 0, 0, 0, 0, 0>(
            __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl Invoke<i32, i32, bool, *mut UpperBoundCallClosure, i32, *const i32, 0, 0, 0, 0, 0, 0>
    for *mut UpperBoundCallClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: i32) -> bool {
        __invoke_13::<UpperBoundCallClosure, i32, i32, bool, i32, i32, 0, 0, 0, 0, 0, 0>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    Invoke<
        T,
        T,
        UniformDistributionWrapper<T, U>,
        MakeFromTupleClosure<UniformDistributionWrapper<T, U>, *mut tuple_2<T, T>>,
        *mut T,
        *mut T,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut MakeFromTupleClosure<UniformDistributionWrapper<T, U>, *mut tuple_2<T, T>>
where
    U: New_2<T>,
    IntervalClosedOpenTag: UniformUpperBound<T>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: T) -> UniformDistributionWrapper<T, U> {
        __invoke_13::<
            MakeFromTupleClosure<UniformDistributionWrapper<T, U>, *mut tuple_2<T, T>>,
            T,
            T,
            UniformDistributionWrapper<T, U>,
            *mut T,
            *mut T,
            0,
            0,
            0,
            0,
            0,
            0,
        >(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const N: usize, V: Copy>
    Invoke<T, T, bool, __value_visitor<__convert_to_bool<U>>, *const __alt<N, V>, *const __alt<N, V>, 0, 0, 0, 0, 0, 0>
    for *mut __value_visitor<__convert_to_bool<U>>
where
    __value_visitor<__convert_to_bool<U>>:
        explore::Call<T, T, bool, *const __alt<N, V>, *const __alt<N, V>, 0, 0, 0, 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: T) -> bool {
        __invoke_13::<
            __value_visitor<__convert_to_bool<U>>,
            T,
            T,
            bool,
            *const __alt<N, V>,
            *const __alt<N, V>,
            0,
            0,
            0,
            0,
            0,
            0,
        >(__args, __args_2, __args_3)
    }
}

impl<U: Copy, T: Copy, V: Copy, T_2: Copy, V_2: Copy> Invoke_13<U, T, V, V_2> for *mut T_2
where
    T_2: builtins_array_gen::Call<U, V_2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: U) { __invoke_18::<T_2, U, V_2>(__args, __args_2) }
}

#[cfg(feature = "builtins")]
impl<T: Copy> Invoke_16<TNode<NativeContext>, TNode<JSPromise>, TNode<JSReceiver>, *mut CodeAssemblerLabel, *mut T>
    for *mut T
where
    T: builtins_async_iterator_gen::Call,
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: TNode<NativeContext>,
        __args_3: TNode<JSPromise>,
        __args_4: TNode<JSReceiver>,
        __args_5: *mut CodeAssemblerLabel,
    ) {
        __invoke_js_promise::<T>(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    Invoke<*mut T, LifetimePosition, bool, *mut U, *mut *mut T, *const LifetimePosition, 0, 0, 0, 0, 0, 0> for *mut U
where
    U: tunable::Call<*const T, LifetimePosition, bool>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut T, __args_3: LifetimePosition) -> bool {
        __invoke_ref_ref::<U, T, LifetimePosition>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        *mut Flag,
        *const rt::c_void,
        bool,
        *mut FindFlagByPointerClosure,
        *mut Flag,
        *const *const rt::c_void,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut FindFlagByPointerClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut Flag, __args_3: *const rt::c_void) -> bool {
        __invoke_ref_ref::<FindFlagByPointerClosure, Flag, *const rt::c_void>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Invoke<
        *mut *mut Tree,
        *const *mut Tree,
        bool,
        *mut ZoneListStableSortClosure<T>,
        *mut *mut Tree,
        *const *mut Tree,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut ZoneListStableSortClosure<T>
where
    ZoneListStableSortClosure<T>: tunable::Call<*const *mut Tree, *const *mut Tree, bool>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut *mut Tree, __args_3: *const *mut Tree) -> bool {
        __invoke_ref_ref::<ZoneListStableSortClosure<T>, *mut Tree, *const *mut Tree>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Invoke<OpIndex, *mut Block, bool, *mut T, *const OpIndex, *const *mut Block, 0, 0, 0, 0, 0, 0> for *mut T
where
    T: tunable::Call<OpIndex, *const Block, bool>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: OpIndex, __args_3: *mut Block) -> bool {
        __invoke_ref_6::<T, OpIndex, Block>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Invoke<
        *const *mut Tree,
        *mut *mut Tree,
        bool,
        *mut ZoneListStableSortClosure<T>,
        *const *mut Tree,
        *mut *mut Tree,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut ZoneListStableSortClosure<T>
where
    ZoneListStableSortClosure<T>: tunable::Call<*const *mut Tree, *const *mut Tree, bool>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const *mut Tree, __args_3: *mut *mut Tree) -> bool {
        __invoke_ref_6::<ZoneListStableSortClosure<T>, *const *mut Tree, *mut Tree>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        *const rt::c_void,
        pair<*const rt::c_void, *const rt::c_void>,
        bool,
        *mut TryFindNodeClosure,
        *const *const rt::c_void,
        *const pair<*const rt::c_void, *const rt::c_void>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut TryFindNodeClosure
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *const rt::c_void,
        __args_3: pair<*const rt::c_void, *const rt::c_void>,
    ) -> bool {
        __invoke_ref_7::<
            TryFindNodeClosure,
            rt::c_void,
            pair<*const rt::c_void, *const rt::c_void>,
            pair<*const rt::c_void, *const rt::c_void>,
        >(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    Invoke<
        *const StateTransition,
        *const VectorI16Allocator,
        bool,
        *mut NextStateClosure,
        *const StateTransition,
        *const VectorI16Allocator,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut NextStateClosure
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const StateTransition, __args_3: *const VectorI16Allocator) -> bool {
        __invoke_ref_7::<NextStateClosure, StateTransition, *const VectorI16Allocator, StateTransition>(
            __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const N: u8, const M: i32, const K: i32>
    Invoke<
        integral_constant<T>,
        integral_constant<T>,
        tuple_2<u16, i16>,
        GetArgumentValuesAsTupleClosure<U>,
        *const integral_constant<T>,
        *const integral_constant<T>,
        N,
        0,
        M,
        K,
        0,
        0,
    > for *mut GetArgumentValuesAsTupleClosure<U>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<T>,
        __args_3: integral_constant<T>,
    ) -> tuple_2<u16, i16> {
        __invoke_bytecode_operand_names_operand::<U, T, i16, N, { BytecodeOperandType::Offset as u8 }, M, K>(
            __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        integral_constant<BytecodeOperandNamesOperandClearRegisters>,
        integral_constant<BytecodeOperandNamesOperandClearRegisters>,
        tuple_2<u16, u16>,
        GetArgumentValuesAsTupleClosure<BytecodeOperandsClearRegisters>,
        *const integral_constant<BytecodeOperandNamesOperandClearRegisters>,
        *const integral_constant<BytecodeOperandNamesOperandClearRegisters>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsClearRegisters>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandClearRegisters>,
        __args_3: integral_constant<BytecodeOperandNamesOperandClearRegisters>,
    ) -> tuple_2<u16, u16> {
        __invoke_bytecode_operand_names_operand::<
            BytecodeOperandsClearRegisters,
            BytecodeOperandNamesOperandClearRegisters,
            u16,
            { Bytecode::ClearRegisters as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandNamesOperandClearRegisters::from_register as i32 },
            { BytecodeOperandNamesOperandClearRegisters::to_register as i32 },
        >(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        integral_constant<BytecodeOperandNamesOperandPushRegister>,
        integral_constant<BytecodeOperandNamesOperandPushRegister>,
        tuple_2<u16, StackCheckFlag>,
        GetArgumentValuesAsTupleClosure<BytecodeOperandsPushRegister>,
        *const integral_constant<BytecodeOperandNamesOperandPushRegister>,
        *const integral_constant<BytecodeOperandNamesOperandPushRegister>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsPushRegister>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandPushRegister>,
        __args_3: integral_constant<BytecodeOperandNamesOperandPushRegister>,
    ) -> tuple_2<u16, StackCheckFlag> {
        __invoke_bytecode_operand_names_operand::<
            BytecodeOperandsPushRegister,
            BytecodeOperandNamesOperandPushRegister,
            StackCheckFlag,
            { Bytecode::PushRegister as u8 },
            { BytecodeOperandType::StackCheckFlag as u8 },
            { BytecodeOperandNamesOperandPushRegister::register_index as i32 },
            { BytecodeOperandNamesOperandPushRegister::stack_check as i32 },
        >(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        integral_constant<BytecodeOperandNamesOperandSetRegister>,
        integral_constant<BytecodeOperandNamesOperandSetRegister>,
        tuple_2<u16, i32>,
        GetArgumentValuesAsTupleClosure<BytecodeOperandsSetRegister>,
        *const integral_constant<BytecodeOperandNamesOperandSetRegister>,
        *const integral_constant<BytecodeOperandNamesOperandSetRegister>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSetRegister>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: integral_constant<BytecodeOperandNamesOperandSetRegister>,
        __args_3: integral_constant<BytecodeOperandNamesOperandSetRegister>,
    ) -> tuple_2<u16, i32> {
        __invoke_bytecode_operand_names_operand::<
            BytecodeOperandsSetRegister,
            BytecodeOperandNamesOperandSetRegister,
            i32,
            { Bytecode::SetRegister as u8 },
            { BytecodeOperandType::Int32 as u8 },
            { BytecodeOperandNamesOperandSetRegister::register_index as i32 },
            { BytecodeOperandNamesOperandSetRegister::value as i32 },
        >(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, _Args0: Copy, X: Copy, Y: Copy, Z: Copy, X_2: Copy, Y_2: Copy, Z_2: Copy>
    Invoke_14<T, U, U, V, W, _Args0, X, Y, Y, Z, X_2, Y_2, Z_2> for *mut _Args0
where
    _Args0: regexp_code_generator::Call_2<T, U, V, W, X_2, Y_2, Z_2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U, __args_4: U, __args_5: V) -> W {
        __invoke_move_2::<_Args0, T, U, V, W, X_2, Y_2, Z_2>(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[cfg(feature = "unittests")]
impl
    Invoke<
        *mut OneOfImplConstructorOfClosure,
        *mut ArbitraryImplBool,
        tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
        AggregateOfImplInitClosureConstructorOfClosure,
        *mut OneOfImplConstructorOfClosure,
        *mut ArbitraryImplBool,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut AggregateOfImplInitClosureConstructorOfClosure
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut OneOfImplConstructorOfClosure,
        __args_3: *mut ArbitraryImplBool,
    ) -> tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool> {
        __invoke_constructor_of_closure(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "tests")]
impl Invoke_2<*mut rt::f80, u32, SubstituteArgIdClosure, *mut rt::f80, 0, (), 0> for *mut SubstituteArgIdClosure {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut rt::f80) -> u32 {
        __invoke_rtf80_substitute_arg_id_closure(__args, __args_2)
    }
}

impl Invoke<i8, i8, bool, Option<unsafe fn(i8, i8) -> bool>, *const i8, *const i8, 0, 0, 0, 0, 0, 0>
    for Option<unsafe fn(i8, i8) -> bool>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i8, __args_3: i8) -> bool {
        __invoke_14::<i8, i8, bool>(__args, __args_2, __args_3)
    }
}

impl Invoke<u16, u16, bool, Option<unsafe fn(u16, u16) -> bool>, *const u16, *const u16, 0, 0, 0, 0, 0, 0>
    for Option<unsafe fn(u16, u16) -> bool>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u16, __args_3: u16) -> bool {
        __invoke_14::<u16, u16, bool>(__args, __args_2, __args_3)
    }
}

impl Invoke<i32, i32, bool, Option<unsafe fn(i32, i32) -> bool>, *const i32, *const i32, 0, 0, 0, 0, 0, 0>
    for Option<unsafe fn(i32, i32) -> bool>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: i32) -> bool {
        __invoke_14::<i32, i32, bool>(__args, __args_2, __args_3)
    }
}

impl
    Invoke<
        *const pair<i32, i32>,
        *const pair<i32, i32>,
        bool,
        *mut Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>,
        *const pair<i32, i32>,
        *const pair<i32, i32>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for Option<unsafe fn(*const pair<i32, i32>, *const pair<i32, i32>) -> bool>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const pair<i32, i32>, __args_3: *const pair<i32, i32>) -> bool {
        __invoke_14::<*const pair<i32, i32>, *const pair<i32, i32>, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        *const TrappingInstructionData,
        *const TrappingInstructionData,
        bool,
        *mut Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>,
        *const TrappingInstructionData,
        *const TrappingInstructionData,
        0,
        0,
        0,
        0,
        0,
        0,
    > for Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *const TrappingInstructionData,
        __args_3: *const TrappingInstructionData,
    ) -> bool {
        __invoke_14::<*const TrappingInstructionData, *const TrappingInstructionData, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    Invoke<
        *const DebugSideTableEntry,
        *const DebugSideTableEntry,
        bool,
        *mut Option<unsafe fn(*const DebugSideTableEntry, *const DebugSideTableEntry) -> bool>,
        *const DebugSideTableEntry,
        *const DebugSideTableEntry,
        0,
        0,
        0,
        0,
        0,
        0,
    > for Option<unsafe fn(*const DebugSideTableEntry, *const DebugSideTableEntry) -> bool>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *const DebugSideTableEntry,
        __args_3: *const DebugSideTableEntry,
    ) -> bool {
        __invoke_14::<*const DebugSideTableEntry, *const DebugSideTableEntry, bool>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    Invoke<
        *const EntryValue,
        *const EntryValue,
        bool,
        *mut Option<unsafe fn(*const EntryValue, *const EntryValue) -> bool>,
        *const EntryValue,
        *const EntryValue,
        0,
        0,
        0,
        0,
        0,
        0,
    > for Option<unsafe fn(*const EntryValue, *const EntryValue) -> bool>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const EntryValue, __args_3: *const EntryValue) -> bool {
        __invoke_14::<*const EntryValue, *const EntryValue, bool>(__args, __args_2, __args_3)
    }
}

impl Invoke<i32, i32, i32, *mut Option<unsafe fn(i32, i32) -> i32>, i32, i32, 0, 0, 0, 0, 0, 0>
    for Option<unsafe fn(i32, i32) -> i32>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: i32) -> i32 {
        __invoke_14::<i32, i32, i32>(__args, __args_2, __args_3)
    }
}

impl
    Invoke<
        i32,
        FunctionRef<unsafe fn(usize) -> bool>,
        i32,
        Option<unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32>,
        i32,
        FunctionRef<unsafe fn(usize) -> bool>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for Option<unsafe fn(i32, FunctionRef<unsafe fn(usize) -> bool>) -> i32>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: FunctionRef<unsafe fn(usize) -> bool>) -> i32 {
        __invoke_14::<i32, FunctionRef<unsafe fn(usize) -> bool>, i32>(__args, __args_2, __args_3)
    }
}

impl Invoke<i16, i16, i16, *mut Option<unsafe fn(i16, i16) -> i16>, i16, i16, 0, 0, 0, 0, 0, 0>
    for Option<unsafe fn(i16, i16) -> i16>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i16, __args_3: i16) -> i16 {
        __invoke_14::<i16, i16, i16>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Invoke<
        *mut isolate::Isolate,
        *const FormattedValue,
        MaybeDirectHandle<T>,
        *mut Option<unsafe fn(*mut isolate::Isolate, *const FormattedValue) -> MaybeDirectHandle<T>>,
        *mut isolate::Isolate,
        *const FormattedValue,
        0,
        0,
        0,
        0,
        0,
        0,
    > for Option<unsafe fn(*mut isolate::Isolate, *const FormattedValue) -> MaybeDirectHandle<T>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut isolate::Isolate,
        __args_3: *const FormattedValue,
    ) -> MaybeDirectHandle<T> {
        __invoke_14::<*mut isolate::Isolate, *const FormattedValue, MaybeDirectHandle<T>>(__args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy> Invoke_2<T, bool, *mut Option<unsafe fn(T) -> bool>, U, 0, (), 0>
    for Option<unsafe fn(T) -> bool>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T) -> bool { __invoke_fn_ref::<T>(__args, __args_2) }
}

#[cfg(feature = "v8")]
impl Invoke_10<*const CanonicalType, *const CanonicalType> for *mut rt::MemberFn {
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *const CanonicalEquality,
        __args_3: *const CanonicalType,
        __args_4: *const CanonicalType,
    ) -> bool {
        __invoke_canonical_type(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl Invoke_10<CanonicalValueType, *const CanonicalValueType> for *mut rt::MemberFn {
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *const CanonicalEquality,
        __args_3: CanonicalValueType,
        __args_4: CanonicalValueType,
    ) -> bool {
        __invoke_canonical_value_type(__args, __args_2, __args_3, __args_4)
    }
}

impl<_Args1: Copy, _Args2: Copy, T: Copy> Invoke_19<_Args1, _Args2> for *const T
where
    T: wasm_wrappers::Call<_Args1, _Args2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2) {
        __invoke_move_4::<T, _Args1, _Args2>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Invoke<*mut ValueNode, *mut ValueNode, ReduceResult, *const T, *mut ValueNode, *mut ValueNode, 0, 0, 0, 0, 0, 0>
    for *const T
where
    T: maglev_graph_builder::Call_3<Self, *mut ValueNode, ReduceResult>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut ValueNode, __args_3: *mut ValueNode) -> ReduceResult {
        __invoke_15::<*const T, *mut ValueNode, ReduceResult, T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Invoke<f64, f64, f64, *mut T, *mut f64, *mut f64, 0, 0, 0, 0, 0, 0> for *mut T
where
    T: maglev_graph_builder::Call_3<Self, f64, f64>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: f64, __args_3: f64) -> f64 {
        __invoke_15::<*mut T, f64, f64, T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Invoke<f32, f32, f32, *mut T, *mut f32, *mut f32, 0, 0, 0, 0, 0, 0> for *mut T
where
    T: maglev_graph_builder::Call_3<Self, f32, f32>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: f32, __args_3: f32) -> f32 {
        __invoke_15::<*mut T, f32, f32, T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<i8, i8, i8, *mut ImplUniform<i8>, *mut i8, *mut i8, 0, 0, 0, 0, 0, 0> for *mut ImplUniform<i8> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i8, __args_3: i8) -> i8 {
        __invoke_15::<*mut ImplUniform<i8>, i8, i8, ImplUniform<i8>>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<i32, i32, i32, *mut ImplUniform<i32>, *mut i32, *mut i32, 0, 0, 0, 0, 0, 0> for *mut ImplUniform<i32> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: i32) -> i32 {
        __invoke_15::<*mut ImplUniform<i32>, i32, i32, ImplUniform<i32>>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<i64, i64, i64, *mut ImplUniform<i64>, *mut i64, *mut i64, 0, 0, 0, 0, 0, 0> for *mut ImplUniform<i64> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i64, __args_3: i64) -> i64 {
        __invoke_15::<*mut ImplUniform<i64>, i64, i64, ImplUniform<i64>>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<isize, isize, isize, *mut ImplUniform<isize>, *mut isize, *mut isize, 0, 0, 0, 0, 0, 0>
    for *mut ImplUniform<isize>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: isize, __args_3: isize) -> isize {
        __invoke_15::<*mut ImplUniform<isize>, isize, isize, ImplUniform<isize>>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<i16, i16, i16, *mut ImplUniform<i16>, *mut i16, *mut i16, 0, 0, 0, 0, 0, 0> for *mut ImplUniform<i16> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i16, __args_3: i16) -> i16 {
        __invoke_15::<*mut ImplUniform<i16>, i16, i16, ImplUniform<i16>>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<u8, u8, u8, *mut ImplUniform<u8>, *mut u8, *mut u8, 0, 0, 0, 0, 0, 0> for *mut ImplUniform<u8> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u8, __args_3: u8) -> u8 {
        __invoke_15::<*mut ImplUniform<u8>, u8, u8, ImplUniform<u8>>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<u32, u32, u32, *mut ImplUniform<u32>, *mut u32, *mut u32, 0, 0, 0, 0, 0, 0> for *mut ImplUniform<u32> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u32, __args_3: u32) -> u32 {
        __invoke_15::<*mut ImplUniform<u32>, u32, u32, ImplUniform<u32>>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<u64, u64, u64, *mut ImplUniform<u64>, *mut u64, *mut u64, 0, 0, 0, 0, 0, 0> for *mut ImplUniform<u64> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u64, __args_3: u64) -> u64 {
        __invoke_15::<*mut ImplUniform<u64>, u64, u64, ImplUniform<u64>>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<usize, usize, usize, *mut ImplUniform<usize>, *mut usize, *mut usize, 0, 0, 0, 0, 0, 0>
    for *mut ImplUniform<usize>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: usize, __args_3: usize) -> usize {
        __invoke_15::<*mut ImplUniform<usize>, usize, usize, ImplUniform<usize>>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<u16, u16, u16, *mut ImplUniform<u16>, *mut u16, *mut u16, 0, 0, 0, 0, 0, 0> for *mut ImplUniform<u16> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u16, __args_3: u16) -> u16 {
        __invoke_15::<*mut ImplUniform<u16>, u16, u16, ImplUniform<u16>>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "fuzzers")]
impl Invoke_8<i32, *const i32> for __convert_to_bool<EqualToVoid> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: i32) -> bool {
        __invoke_void_equal_to___convert_to_bool_i32(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke_8<monostate, *const monostate> for __convert_to_bool<EqualToVoid> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: monostate, __args_3: monostate) -> bool {
        __invoke_monostate(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "fuzzers")]
impl Invoke_15 for __convert_to_bool<EqualToVoid> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const basic_string<i8>, __args_3: *const basic_string<i8>) -> bool {
        __invoke_void_equal_to___convert_to_bool_string(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke_8<BinaryOperationHint, *const BinaryOperationHint> for __convert_to_bool<EqualToVoid> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: BinaryOperationHint, __args_3: BinaryOperationHint) -> bool {
        __invoke_binary_operation_hint(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke_8<CompareOperationHint, *const CompareOperationHint> for __convert_to_bool<EqualToVoid> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: CompareOperationHint, __args_3: CompareOperationHint) -> bool {
        __invoke_compare_operation_hint(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "fuzzers")]
impl Invoke_8<i32, *const i32> for __convert_to_bool<not_equal_to> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: i32) -> bool {
        __invoke_void_not_equal_to___convert_to_bool_i32(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "fuzzers")]
impl Invoke_15 for __convert_to_bool<not_equal_to> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const basic_string<i8>, __args_3: *const basic_string<i8>) -> bool {
        __invoke_void_not_equal_to___convert_to_bool_string(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Invoke<i8, i8, bool, *mut __equal_to, T, *mut i8, 0, 0, 0, 0, 0, 0> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i8, __args_3: i8) -> bool {
        __invoke_equal_to(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke<i8, i8, bool, *mut __equal_to, *const i8, *const i8, 0, 0, 0, 0, 0, 0> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i8, __args_3: i8) -> bool {
        __invoke_equal_to(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke<i8, u8, bool, *mut __equal_to, *const i8, *const u8, 0, 0, 0, 0, 0, 0> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i8, __args_3: u8) -> bool {
        __invoke_u8_equal_to(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<i32, i32, bool, *mut __equal_to, *const i32, *const i32, 0, 0, 0, 0, 0, 0> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: i32) -> bool {
        __invoke_equal_to_2(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke<i32, i32, bool, *mut __equal_to, *mut i32, *mut i32, 0, 0, 0, 0, 0, 0> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: i32) -> bool {
        __invoke_equal_to_2(__args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    Invoke<T, T, bool, *mut __equal_to, *const pair<U, V>, *const pair<U, V>, 0, 0, 0, 0, 0, 0> for __equal_to
where
    T: utility::Eq<U, V>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: T) -> bool {
        __invoke_pair::<T, U, V>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke<u8, i8, bool, *mut __equal_to, *const u8, *const i8, 0, 0, 0, 0, 0, 0> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u8, __args_3: i8) -> bool { __invoke_i8(__args, __args_2, __args_3) }
}

#[cfg(feature = "unittests")]
impl Invoke<u8, u8, bool, *mut __equal_to, *const u8, *const u8, 0, 0, 0, 0, 0, 0> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u8, __args_3: u8) -> bool {
        __invoke_equal_to_3(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<u8, u8, bool, *mut __equal_to, *mut u8, *mut u8, 0, 0, 0, 0, 0, 0> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u8, __args_3: u8) -> bool {
        __invoke_equal_to_3(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<usize, usize, bool, *mut __equal_to, *const usize, *const usize, 0, 0, 0, 0, 0, 0> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: usize, __args_3: usize) -> bool {
        __invoke_equal_to_4(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke<usize, usize, bool, *mut __equal_to, *mut usize, *mut usize, 0, 0, 0, 0, 0, 0> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: usize, __args_3: usize) -> bool {
        __invoke_equal_to_4(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke<u16, u16, bool, *mut __equal_to, *const u16, *const u16, 0, 0, 0, 0, 0, 0> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u16, __args_3: u16) -> bool { __invoke_u16(__args, __args_2, __args_3) }
}

#[cfg(feature = "unittests")]
impl Invoke<TestClass1, TestClass1, bool, *mut __equal_to, *const TestClass1, *const TestClass1, 0, 0, 0, 0, 0, 0>
    for __equal_to
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: TestClass1, __args_3: TestClass1) -> bool {
        __invoke_test_class1(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    Invoke<
        *const NumberFormatSpan,
        *const NumberFormatSpan,
        bool,
        *mut __equal_to,
        *const NumberFormatSpan,
        *const NumberFormatSpan,
        0,
        0,
        0,
        0,
        0,
        0,
    > for __equal_to
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const NumberFormatSpan, __args_3: *const NumberFormatSpan) -> bool {
        __invoke_number_format_span(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    Invoke<
        TaggedObject,
        TaggedObject,
        bool,
        *mut __equal_to,
        *const TaggedObject,
        *const TaggedObject,
        0,
        0,
        0,
        0,
        0,
        0,
    > for __equal_to
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: TaggedObject, __args_3: TaggedObject) -> bool {
        __invoke_object(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke<OpIndex, OpIndex, bool, *mut __equal_to, *const OpIndex, *const OpIndex, 0, 0, 0, 0, 0, 0> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: OpIndex, __args_3: OpIndex) -> bool {
        __invoke_op_index(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "torque_base")]
impl
    Invoke<
        *const types::Type,
        *const types::Type,
        bool,
        *mut __equal_to,
        *const *const types::Type,
        *const *const types::Type,
        0,
        0,
        0,
        0,
        0,
        0,
    > for __equal_to
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const types::Type, __args_3: *const types::Type) -> bool {
        type_traits::__invoke_equal_to(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    Invoke<
        *const liftoff_inspection_unittest::DebugSideTableEntry,
        *const liftoff_inspection_unittest::DebugSideTableEntry,
        bool,
        *mut __equal_to,
        *const liftoff_inspection_unittest::DebugSideTableEntry,
        *const liftoff_inspection_unittest::DebugSideTableEntry,
        0,
        0,
        0,
        0,
        0,
        0,
    > for __equal_to
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *const liftoff_inspection_unittest::DebugSideTableEntry,
        __args_3: *const liftoff_inspection_unittest::DebugSideTableEntry,
    ) -> bool {
        __invoke_equal_to_5::<liftoff_inspection_unittest::DebugSideTableEntry>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    Invoke<
        *const EntryValue,
        *const EntryValue,
        bool,
        *mut __equal_to,
        *const EntryValue,
        *const EntryValue,
        0,
        0,
        0,
        0,
        0,
        0,
    > for __equal_to
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const EntryValue, __args_3: *const EntryValue) -> bool {
        __invoke_equal_to_5::<EntryValue>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke<ValueType, ValueType, bool, *mut __equal_to, *const ValueType, *const ValueType, 0, 0, 0, 0, 0, 0>
    for __equal_to
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: ValueType, __args_3: ValueType) -> bool {
        __invoke_value_type(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke<f64, f64, bool, *mut __equal_to, *mut f64, *mut f64, 0, 0, 0, 0, 0, 0> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: f64, __args_3: f64) -> bool { __invoke_f64(__args, __args_2, __args_3) }
}

#[cfg(feature = "v8")]
impl Invoke<f32, f32, bool, *mut __equal_to, *mut f32, *mut f32, 0, 0, 0, 0, 0, 0> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: f32, __args_3: f32) -> bool { __invoke_f32(__args, __args_2, __args_3) }
}

#[cfg(feature = "v8")]
impl Invoke<u32, u32, bool, *mut __equal_to, *mut u32, *mut u32, 0, 0, 0, 0, 0, 0> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u32, __args_3: u32) -> bool {
        __invoke_u32_ref(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<*mut Node, *mut Node, bool, *mut __equal_to, *const *mut Node, *const *mut Node, 0, 0, 0, 0, 0, 0>
    for __equal_to
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut Node, __args_3: *mut Node) -> bool {
        __invoke_ptr_ptr::<Node>(__args, __args_2, __args_3)
    }
}

impl
    Invoke<
        *mut rt::c_void,
        *mut rt::c_void,
        bool,
        *mut __equal_to,
        *const *mut rt::c_void,
        *const *mut rt::c_void,
        0,
        0,
        0,
        0,
        0,
        0,
    > for __equal_to
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut rt::c_void, __args_3: *mut rt::c_void) -> bool {
        __invoke_ptr_ptr::<rt::c_void>(__args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy> Invoke_2<T, T, *mut __identity, U, 0, (), 0> for __identity {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T) -> T { __invoke_identity::<T>(__args, __args_2) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Invoke_5<i32, T, *const i32> for LessVoid {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: i32) -> bool {
        __invoke_i32_void(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Invoke_5<pair<usize, i32>, T, U> for LessVoid {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: pair<usize, i32>, __args_3: pair<usize, i32>) -> bool {
        __invoke_void(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Invoke_5<u32, T, *const u32> for LessVoid {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u32, __args_3: u32) -> bool { __invoke_u32(__args, __args_2, __args_3) }
}

#[cfg(feature = "v8")]
impl Invoke_3<usize, usize, *mut LessVoid, *const usize, *const usize> for LessVoid {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: usize, __args_3: usize) -> bool {
        __invoke_usize(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke_5<SourcePositionTuple, *const SourcePositionTuple, *const SourcePositionTuple> for LessVoid {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: SourcePositionTuple, __args_3: SourcePositionTuple) -> bool {
        __invoke_source_position_tuple(__args, __args_2, __args_3)
    }
}

impl<T: Copy> Invoke_3<*mut T, *const T, *mut LessVoid, *mut *mut T, *const *const T> for LessVoid {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut T, __args_3: *const T) -> bool {
        __invoke_ptr_ptr_ref::<T>(__args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy> Invoke_3<*mut T, *mut T, *mut LessVoid, U, *const *mut T> for LessVoid {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut T, __args_3: *mut T) -> bool {
        __invoke_ptr_2::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke_3<UseInterval, UseInterval, *mut LessVoid, *mut UseInterval, *const UseInterval> for LessVoid {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: UseInterval, __args_3: UseInterval) -> bool {
        __invoke_use_interval(__args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy> Invoke_4<T, U, 0> for Option<unsafe fn() -> T> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> T { __invoke_5::<T>(__args) }
}

#[cfg(feature = "v8")]
impl<const N: usize, T: Copy, const M: usize>
    Invoke<
        FormattedStringPartI8<[i8; N]>,
        FormattedStringPart<T>,
        array<i8, M>,
        Option<unsafe fn(usize, T) -> array<i8, M>>,
        *const FormattedStringPartI8<[i8; N]>,
        *const FormattedStringPart<T>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for Option<unsafe fn(usize, T) -> array<i8, M>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: FormattedStringPartI8<[i8; N]>,
        __args_3: FormattedStringPart<T>,
    ) -> array<i8, M> {
        __invoke_16::<usize, T, array<i8, M>, FormattedStringPartI8<[i8; N]>, FormattedStringPart<T>>(
            __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "unittests")]
impl Invoke<Float32, Float32, Float32, *mut Option<unsafe fn(u32, u32) -> Float32>, Float32, Float32, 0, 0, 0, 0, 0, 0>
    for Option<unsafe fn(u32, u32) -> Float32>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: Float32, __args_3: Float32) -> Float32 {
        __invoke_16::<u32, u32, Float32, Float32, Float32>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<const M: usize, const K: usize, T: Copy, const N: usize>
    Invoke_14<
        FormattedStringPartI8<[i8; M]>,
        FormattedStringPart<usize>,
        FormattedStringPartI8<[i8; K]>,
        FormattedStringPart<T>,
        array<i8, N>,
        Option<unsafe fn(usize, usize, usize, T) -> array<i8, N>>,
        *const FormattedStringPartI8<[i8; M]>,
        *const FormattedStringPart<usize>,
        *const FormattedStringPartI8<[i8; K]>,
        *const FormattedStringPart<T>,
        (),
        (),
        (),
    > for Option<unsafe fn(usize, usize, usize, T) -> array<i8, N>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: FormattedStringPartI8<[i8; M]>,
        __args_3: FormattedStringPart<usize>,
        __args_4: FormattedStringPartI8<[i8; K]>,
        __args_5: FormattedStringPart<T>,
    ) -> array<i8, N> {
        __invoke_usize_formatted_string_part::<T, N, M, K>(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

impl<_Args1: Copy> Invoke_2<_Args1, _Args1, *mut identity, _Args1, 0, (), 0> for identity {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1) -> _Args1 { __invoke_identity_2::<_Args1>(__args, __args_2) }
}

#[cfg(feature = "v8")]
impl Invoke_2<usize, bool, *mut logical_not, *mut usize, 0, (), 0> for logical_not {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: usize) -> bool { __invoke_usize_logical_not_ref(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl Invoke<u32, u32, u32, *mut plus<u32>, u32, u32, 0, 0, 0, 0, 0, 0> for plus<u32> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u32, __args_3: u32) -> u32 {
        crate::test_::unittests::copies::lib::type_traits::__invoke_u32(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<u16, u16, u16, *mut plus<u16>, u16, u16, 0, 0, 0, 0, 0, 0> for plus<u16> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u16, __args_3: u16) -> u16 {
        crate::test_::unittests::copies::lib::type_traits::__invoke_u16(__args, __args_2, __args_3)
    }
}

impl<T: Copy> Invoke<i32, i32, bool, *mut RangesLess, T, *const i32, 0, 0, 0, 0, 0, 0> for RangesLess {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: i32) -> bool {
        __invoke_i32_less(__args, __args_2, __args_3)
    }
}

impl Invoke<i32, i32, bool, *mut RangesLess, i32, i32, 0, 0, 0, 0, 0, 0> for RangesLess {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: i32) -> bool {
        __invoke_i32_less(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl Invoke<isize, isize, bool, *mut RangesLess, *mut isize, *mut isize, 0, 0, 0, 0, 0, 0> for RangesLess {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: isize, __args_3: isize) -> bool {
        crate::src::copies::lib::type_traits::__invoke_isize(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    Invoke<
        *mut *mut Isolate,
        *mut Local<SharedArrayBuffer>,
        Maybe<u32>,
        *mut IgnoreArgs<ReturnActionImplU32>,
        *mut Isolate,
        Local<SharedArrayBuffer>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut IgnoreArgs<ReturnActionImplU32>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut *mut Isolate,
        __args_3: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        __invoke_impl_ignore_args_ref::<Maybe<u32>, Maybe<u32>, Local<SharedArrayBuffer>>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    Invoke<
        *mut *mut Isolate,
        *mut u32,
        MaybeLocal<SharedArrayBuffer>,
        *mut IgnoreArgs<ReturnActionImplSharedArrayBuffer>,
        *mut Isolate,
        u32,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut IgnoreArgs<ReturnActionImplSharedArrayBuffer>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut *mut Isolate, __args_3: *mut u32) -> MaybeLocal<SharedArrayBuffer> {
        __invoke_impl_ignore_args_ref::<Local<SharedArrayBuffer>, MaybeLocal<SharedArrayBuffer>, u32>(
            __args, __args_2, __args_3,
        )
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy> Invoke_2<*mut Isolate, U, *mut OnceActionStdFunctionAdaptor<T>, *mut Isolate, 0, (), 0>
    for OnceActionStdFunctionAdaptor<T>
where
    T: value_serializer_unittest::Call_2<U>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut Isolate) -> U {
        __invoke_test_body_closure_2::<T, U>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl Invoke_4<usize, *mut OnceActionStdFunctionAdaptorUsize, 0> for OnceActionStdFunctionAdaptorUsize {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> usize { __invoke_usize_once_impl_std_function_adaptor_ref(__args) }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    Invoke<
        *mut Isolate,
        Local<v8_object::Object>,
        Maybe<bool>,
        *mut OnceActionStdFunctionAdaptor<T>,
        *mut Isolate,
        Local<v8_object::Object>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for OnceActionStdFunctionAdaptor<T>
where
    T: value_serializer_unittest::Call_3<Local<v8_object::Object>, Maybe<bool>>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut Isolate, __args_3: Local<v8_object::Object>) -> Maybe<bool> {
        __invoke_test_body_closure::<T, Local<v8_object::Object>, Maybe<bool>>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>, *mut OnceActionStdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure>, *mut Isolate, u32, 0, 0, 0, 0, 0, 0> for OnceActionStdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut Isolate, __args_3: u32) -> MaybeLocal<SharedArrayBuffer> { __invoke_test_body_closure::<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure, u32, MaybeLocal<SharedArrayBuffer>>(__args, __args_2, __args_3) }
}

#[cfg(feature = "unittests")]
impl
    Invoke<
        *mut *mut Isolate,
        *mut Local<SharedArrayBuffer>,
        Maybe<u32>,
        *mut OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>,
        *mut Isolate,
        Local<SharedArrayBuffer>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut *mut Isolate,
        __args_3: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        __invoke_isolate(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    Invoke_2<
        *mut *mut Node,
        Reduction,
        *mut OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsReduction>,
        *mut Node,
        0,
        (),
        0,
    > for OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsReduction>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut *mut Node) -> Reduction { __invoke_node(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl Invoke_12<*mut OnceActionStdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>
    for OnceActionStdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) {
        crate::test_::unittests::copies::lib::type_traits::__invoke_test_body_closure(__args)
    }
}

#[cfg(feature = "unittests")]
impl Invoke_4<usize, *mut ReturnActionImpl<i32, usize>, 0> for ReturnActionImpl<i32, usize> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> usize { __invoke_usize_impl_ref(__args) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Invoke_2<*mut T, U, *mut TypedExpectationActionAdaptor<function_3<*mut T, U>>, *mut T, 0, (), 0>
    for TypedExpectationActionAdaptor<function_3<*mut T, U>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut T) -> U { __invoke_action_adaptor_2::<T, U>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl Invoke_4<usize, *mut TypedExpectationActionAdaptor<function_2<usize>>, 0>
    for TypedExpectationActionAdaptor<function_2<usize>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> usize {
        crate::test_::unittests::copies::lib::type_traits::__invoke_action_adaptor(__args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    Invoke<
        *mut Isolate,
        Local<T>,
        Maybe<U>,
        *mut TypedExpectationActionAdaptor<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>,
        *mut Isolate,
        Local<T>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for TypedExpectationActionAdaptor<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut Isolate, __args_3: Local<T>) -> Maybe<U> {
        __invoke_action_adaptor::<*mut Local<T>, Maybe<U>, Local<T>>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl
    Invoke<
        *mut Isolate,
        u32,
        MaybeLocal<SharedArrayBuffer>,
        *mut TypedExpectationActionAdaptor<function_44>,
        *mut Isolate,
        u32,
        0,
        0,
        0,
        0,
        0,
        0,
    > for TypedExpectationActionAdaptor<function_44>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut Isolate, __args_3: u32) -> MaybeLocal<SharedArrayBuffer> {
        __invoke_action_adaptor::<u32, MaybeLocal<SharedArrayBuffer>, u32>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl Invoke_12<*mut TypedExpectationActionAdaptor<function_6>> for TypedExpectationActionAdaptor<function_6> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) {
        crate::test_::unittests::copies::lib::type_traits::__invoke_action_adaptor_2(__args)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_3<*mut LiveRange, *mut LiveRange, *mut InactiveLiveRangeOrdering, *const *mut LiveRange, *mut *mut LiveRange>
    for InactiveLiveRangeOrdering
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut LiveRange, __args_3: *mut LiveRange) -> bool {
        __invoke_live_range(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> Invoke_3<*mut LiveRange, *mut LiveRange, *mut LiveRangeOrdering, T, U> for LiveRangeOrdering {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut LiveRange, __args_3: *mut LiveRange) -> bool {
        __invoke_live_range_ordering(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_3<
        *mut TopLevelLiveRange,
        *mut TopLevelLiveRange,
        *mut LiveRangeOrdering,
        *mut *mut TopLevelLiveRange,
        *const *mut TopLevelLiveRange,
    > for LiveRangeOrdering
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut TopLevelLiveRange, __args_3: *mut TopLevelLiveRange) -> bool {
        __invoke_top_level_live_range(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke<
        *const DebugSideTableEntry,
        *const DebugSideTableEntry,
        bool,
        *mut EntryPositionLess,
        *const DebugSideTableEntry,
        *const DebugSideTableEntry,
        0,
        0,
        0,
        0,
        0,
        0,
    > for EntryPositionLess
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *const DebugSideTableEntry,
        __args_3: *const DebugSideTableEntry,
    ) -> bool {
        __invoke_debug_side_table_entry(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Invoke_20<span<u8, *const u8>, T, *const pair<span<u8, *const u8>, T>, *mut pair<span<u8, *const u8>, T>>
    for *mut FirstLessThan<T>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *const pair<span<u8, *const u8>, T>,
        __args_3: *mut pair<span<u8, *const u8>, T>,
    ) -> bool {
        __invoke_u8_span_pair_ref::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    Invoke<
        *mut pair<span<u8, *const u8>, T>,
        *const pair<span<u8, *const u8>, T>,
        bool,
        *mut FirstLessThan<T>,
        *mut pair<span<u8, *const u8>, T>,
        *const pair<span<u8, *const u8>, T>,
        0,
        0,
        0,
        0,
        0,
        0,
    > for *mut FirstLessThan<T>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut pair<span<u8, *const u8>, T>,
        __args_3: *const pair<span<u8, *const u8>, T>,
    ) -> bool {
        __invoke_u8_span_pair::<T>(__args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy> Invoke_13<*mut T, *mut Option<unsafe fn(*mut T)>, U, ()> for Option<unsafe fn(*mut T)> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut T) { __invoke_fn_ref_2::<T>(__args, __args_2) }
}

impl<T: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, U: Copy> Invoke_16<*mut T, _Args2, _Args3, _Args4, U>
    for Option<unsafe fn(*mut T, _Args2, _Args3, _Args4)>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut T, __args_3: _Args2, __args_4: _Args3, __args_5: _Args4) {
        __invoke_12::<T, _Args2, _Args3, _Args4>(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_6<
        ObjectConversion,
        Register,
        Register,
        *mut ToNumberOrNumeric,
        ZoneLabelRef,
        *mut Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>,
    > for Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: ObjectConversion,
        __args_4: Register,
        __args_5: Register,
        __args_6: *mut ToNumberOrNumeric,
        __args_7: ZoneLabelRef,
    ) {
        __invoke_object_conversion(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_17<
        Register,
        Register,
        *mut StoreContextSlotWithWriteBarrier,
        ZoneLabelRef,
        *mut Option<
            unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
        >,
    > for Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: Register,
        __args_4: Register,
        __args_5: Register,
        __args_6: Register,
        __args_7: *mut StoreContextSlotWithWriteBarrier,
        __args_8: ZoneLabelRef,
        __args_9: ZoneLabelRef,
    ) {
        crate::src::copies::lib::type_traits::__invoke_register_register(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_6<
        Register,
        Register,
        Register,
        RegisterSnapshot,
        ZoneLabelRef,
        *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>,
    > for Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: Register,
        __args_4: Register,
        __args_5: Register,
        __args_6: RegisterSnapshot,
        __args_7: ZoneLabelRef,
    ) {
        __invoke_register_register_snapshot(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
    }
}

#[cfg(feature = "v8")]
impl<_Args2: Copy, _Args5: Copy, V: Copy, T: Copy, U: Copy>
    Invoke_6<
        _Args2,
        Register,
        Register,
        _Args5,
        *mut V,
        *mut Option<unsafe fn(*mut MaglevAssembler, T, u8, u8, U, *mut V)>,
    > for Option<unsafe fn(*mut MaglevAssembler, T, u8, u8, U, *mut V)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: _Args2,
        __args_4: Register,
        __args_5: Register,
        __args_6: _Args5,
        __args_7: *mut V,
    ) {
        __invoke_register_register::<T, U, V, _Args2, _Args5>(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_7<
        Register,
        Register,
        *mut LoadContextSlot,
        ZoneLabelRef,
        *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>,
    > for Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: Register,
        __args_4: Register,
        __args_5: *mut LoadContextSlot,
        __args_6: ZoneLabelRef,
    ) {
        crate::src::copies::lib::type_traits::__invoke_register_zone_label_ref(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_17<
        RegisterSnapshot,
        MapRef,
        bool,
        optional<Register>,
        *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
    > for Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: Register,
        __args_4: Register,
        __args_5: RegisterSnapshot,
        __args_6: MapRef,
        __args_7: bool,
        __args_8: ZoneLabelRef,
        __args_9: optional<Register>,
    ) {
        __invoke_register_map_ref(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    Invoke_7<T, Register, U, *mut V, *mut Option<unsafe fn(*mut MaglevAssembler, W, u8, X, *mut V)>>
    for Option<unsafe fn(*mut MaglevAssembler, W, u8, X, *mut V)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: T,
        __args_4: Register,
        __args_5: U,
        __args_6: *mut V,
    ) {
        __invoke_register::<W, X, *mut V, T, U>(__args, __args_2, __args_3, __args_4, __args_5, __args_6)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_7<
        ZoneLabelRef,
        Register,
        Register,
        RegisterSnapshot,
        *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>,
    > for Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: ZoneLabelRef,
        __args_4: Register,
        __args_5: Register,
        __args_6: RegisterSnapshot,
    ) {
        __invoke_register::<usize, u8, RegisterSnapshot, ZoneLabelRef, Register>(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6,
        )
    }
}

#[cfg(feature = "v8")]
impl<_Args2: Copy>
    Invoke_7<
        _Args2,
        Register,
        ZoneLabelRef,
        ZoneLabelRef,
        *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    > for Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: _Args2,
        __args_4: Register,
        __args_5: ZoneLabelRef,
        __args_6: ZoneLabelRef,
    ) {
        __invoke_register_zone_label_ref::<_Args2>(__args, __args_2, __args_3, __args_4, __args_5, __args_6)
    }
}

#[cfg(feature = "v8")]
impl Invoke_18<Register, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, u8, usize)>>
    for Option<unsafe fn(*mut MaglevAssembler, u8, usize)>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: Register, __args_4: ZoneLabelRef) {
        __invoke_register_maglev_assembler(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> Invoke_9<T, U, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, u8, V, usize)>>
    for Option<unsafe fn(*mut MaglevAssembler, u8, V, usize)>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: T, __args_4: U, __args_5: ZoneLabelRef) {
        __invoke_fn::<u8, V, usize, T, U, ZoneLabelRef>(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[cfg(feature = "v8")]
impl Invoke_9<ZoneLabelRef, ZoneLabelRef, Register, *mut Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>>
    for Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: ZoneLabelRef,
        __args_4: ZoneLabelRef,
        __args_5: Register,
    ) {
        __invoke_fn::<usize, usize, u8, ZoneLabelRef, ZoneLabelRef, Register>(
            __args, __args_2, __args_3, __args_4, __args_5,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_11<
        BuiltinStringPrototypeCharCodeOrCodePointAtMode,
        RegisterSnapshot,
        ZoneLabelRef,
        Register,
        Register,
        *mut Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>,
    > for Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: BuiltinStringPrototypeCharCodeOrCodePointAtMode,
        __args_4: RegisterSnapshot,
        __args_5: ZoneLabelRef,
        __args_6: Register,
        __args_7: Register,
        __args_8: Register,
    ) {
        __invoke_builtin_string_prototype_char_code_or_code_point_at_mode(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_9<
        *mut CheckValueEqualsString,
        ZoneLabelRef,
        DeoptimizeReason,
        *mut Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>,
    > for Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: *mut CheckValueEqualsString,
        __args_4: ZoneLabelRef,
        __args_5: DeoptimizeReason,
    ) {
        __invoke_check_value_equals_string(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_6<
        RegisterSnapshot,
        Register,
        Builtin,
        i32,
        ZoneLabelRef,
        *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
    > for Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: RegisterSnapshot,
        __args_4: Register,
        __args_5: Builtin,
        __args_6: i32,
        __args_7: ZoneLabelRef,
    ) {
        __invoke_register_snapshot_zone_label_ref_i32(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_6<
        RegisterSnapshot,
        Register,
        Builtin,
        Register,
        ZoneLabelRef,
        *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
    > for Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: RegisterSnapshot,
        __args_4: Register,
        __args_5: Builtin,
        __args_6: Register,
        __args_7: ZoneLabelRef,
    ) {
        __invoke_register_snapshot_zone_label_ref_register(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_6<
        RegisterSnapshot,
        ZoneLabelRef,
        Register,
        Register,
        Register,
        *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
    > for Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: RegisterSnapshot,
        __args_4: ZoneLabelRef,
        __args_5: Register,
        __args_6: Register,
        __args_7: Register,
    ) {
        __invoke_register_snapshot_register_zone_label_ref(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_6<
        RegisterSnapshot,
        ZoneLabelRef,
        Register,
        Register,
        *mut MigrateMapIfNeeded,
        *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
    > for Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: RegisterSnapshot,
        __args_4: ZoneLabelRef,
        __args_5: Register,
        __args_6: Register,
        __args_7: *mut MigrateMapIfNeeded,
    ) {
        __invoke_register_snapshot_migrate_map_if_needed(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_11<
        ZoneLabelRef,
        Register,
        i32,
        RegisterSnapshot,
        TrustedPointerTag,
        *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
    > for Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: ZoneLabelRef,
        __args_4: Register,
        __args_5: i32,
        __args_6: Register,
        __args_7: RegisterSnapshot,
        __args_8: TrustedPointerTag,
    ) {
        __invoke_zone_label_ref_i32_trusted_pointer_tag(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_11<
        ZoneLabelRef,
        Register,
        i32,
        RegisterSnapshot,
        ValueIsCompressed,
        *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>,
    > for Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: ZoneLabelRef,
        __args_4: Register,
        __args_5: i32,
        __args_6: Register,
        __args_7: RegisterSnapshot,
        __args_8: ValueIsCompressed,
    ) {
        __invoke_zone_label_ref_i32_value_is_compressed(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_11<
        ZoneLabelRef,
        Register,
        Register,
        RegisterSnapshot,
        ValueIsCompressed,
        *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>,
    > for Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: ZoneLabelRef,
        __args_4: Register,
        __args_5: Register,
        __args_6: Register,
        __args_7: RegisterSnapshot,
        __args_8: ValueIsCompressed,
    ) {
        __invoke_zone_label_ref_register_register(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
        )
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Invoke_9<ZoneLabelRef, Register, *mut T, *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut T)>>
    for Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut T)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: ZoneLabelRef,
        __args_4: Register,
        __args_5: *mut T,
    ) {
        __invoke_zone_label_ref_register::<T>(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_7<
        ZoneLabelRef,
        *mut CheckedInternalizedString,
        Register,
        Register,
        *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>,
    > for Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: ZoneLabelRef,
        __args_4: *mut CheckedInternalizedString,
        __args_5: Register,
        __args_6: Register,
    ) {
        __invoke_zone_label_ref_register_checked_internalized_string(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6,
        )
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_7<
        ZoneLabelRef,
        *mut FunctionEntryStackCheck,
        Builtin,
        i32,
        *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>,
    > for Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: ZoneLabelRef,
        __args_4: *mut FunctionEntryStackCheck,
        __args_5: Builtin,
        __args_6: i32,
    ) {
        __invoke_zone_label_ref_builtin(__args, __args_2, __args_3, __args_4, __args_5, __args_6)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, _Args6: Copy, U: Copy>
    Invoke_6<
        ZoneLabelRef,
        *mut T,
        Register,
        Register,
        _Args6,
        *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut T, u8, u8, U)>,
    > for Option<unsafe fn(*mut MaglevAssembler, usize, *mut T, u8, u8, U)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: ZoneLabelRef,
        __args_4: *mut T,
        __args_5: Register,
        __args_6: Register,
        __args_7: _Args6,
    ) {
        __invoke_zone_label_ref_ptr::<T, U, _Args6>(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_18<
        ZoneLabelRef,
        *mut maglev_ir::Node,
        *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut maglev_ir::Node)>,
    > for Option<unsafe fn(*mut MaglevAssembler, usize, *mut maglev_ir::Node)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: ZoneLabelRef,
        __args_4: *mut maglev_ir::Node,
    ) {
        __invoke_zone_label_ref_fn(__args, __args_2, __args_3, __args_4)
    }
}

#[cfg(feature = "v8")]
impl
    Invoke_9<
        ZoneLabelRef,
        *mut maglev_ir::Node,
        ReduceInterruptBudgetType,
        *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut maglev_ir::Node, i32)>,
    > for Option<unsafe fn(*mut MaglevAssembler, usize, *mut maglev_ir::Node, i32)>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut MaglevAssembler,
        __args_3: ZoneLabelRef,
        __args_4: *mut maglev_ir::Node,
        __args_5: ReduceInterruptBudgetType,
    ) {
        __invoke_zone_label_ref_reduce_interrupt_budget_type(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper<_Ret> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Ret>,
}

#[cfg(feature = "v8")]
pub type InvokeVoidReturnWrapperDuration = __invoke_void_return_wrapper<result<UniquePtrDuration, TemporalError>>;

#[cfg(feature = "v8")]
pub type InvokeVoidReturnWrapperInstant = __invoke_void_return_wrapper<result<UniquePtrInstant, TemporalError>>;

#[cfg(feature = "v8")]
pub type InvokeVoidReturnWrapperParsedDate = __invoke_void_return_wrapper<result<UniquePtrParsedDate, TemporalError>>;

#[cfg(feature = "v8")]
pub type InvokeVoidReturnWrapperParsedDateTime =
    __invoke_void_return_wrapper<result<UniquePtrParsedDateTime, TemporalError>>;

#[cfg(feature = "v8")]
pub type InvokeVoidReturnWrapperParsedZonedDateTime =
    __invoke_void_return_wrapper<result<UniquePtrParsedZonedDateTime, TemporalError>>;

#[cfg(feature = "v8")]
pub type InvokeVoidReturnWrapperPlainTime = __invoke_void_return_wrapper<result<UniquePtrPlainTime, TemporalError>>;

#[cfg(feature = "v8")]
pub type InvokeVoidReturnWrapperOwnedRelativeTo = __invoke_void_return_wrapper<result<OwnedRelativeTo, TemporalError>>;

#[cfg(feature = "v8")]
pub type InvokeVoidReturnWrapperWord32 = __invoke_void_return_wrapper<V<WordWithBits<32>>>;

impl<_Ret: Copy> __invoke_void_return_wrapper<_Ret> {
    #[inline]
    pub unsafe fn __call_3<T: Copy, U: Copy, V: Copy, _Args1: Copy, W: Copy, const N: i32>(
        __args: T,
        __args_2: U,
    ) -> _Ret
    where
        T: Invoke_2<U, _Ret, *mut V, _Args1, 0, W, N>,
    {
        <T as Invoke_2<U, _Ret, *mut V, _Args1, 0, W, N>>::__invoke(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call<T: Copy, U: Copy>(__args: T) -> _Ret
    where
        T: Invoke_4<_Ret, *mut U, 0>,
    {
        <T as Invoke_4<_Ret, *mut U, 0>>::__invoke(__args)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __call_ref<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy>(
        __args: *mut T,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: _Args3,
    ) -> _Ret
    where
        T: phase::Call<_Args1, _Args2, _Args3, _Ret>,
    {
        __invoke_9::<T, _Args1, _Args2, _Args3, _Ret>(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_ref_2<T: Copy, U: Copy, V: Copy, W: Copy, _Args1: Copy, _Args2: Copy>(
        __args: T,
        __args_2: U,
        __args_3: V,
    ) -> _Ret
    where
        T: Invoke<U, V, _Ret, *mut W, _Args1, _Args2, 0, 0, 0, 0, 0, 0>,
    {
        <T as Invoke<U, V, _Ret, *mut W, _Args1, _Args2, 0, 0, 0, 0, 0, 0>>::__invoke(__args, __args_2, __args_3)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_2<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy>(
        __args: *mut T,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: _Args3,
        __args_5: _Args4,
    ) -> _Ret
    where
        T: unary_op_assembler::Call<_Args1, _Args2, _Args3, _Args4, _Ret, 0>,
    {
        __invoke_ref_2::<T, _Args1, _Args2, _Args3, _Args4, _Ret, 0>(__args, __args_2, __args_3, __args_4, __args_5)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __call_move<T: Copy, _Args1: Copy>(ret: *mut _Ret, __args: *mut T, __args_2: _Args1)
    where
        T: intl_objects::Call<_Ret, _Args1>,
    {
        __invoke_ref_move_2::<_Ret, T, _Args1>(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_move_2<T: Copy, _Args1: Copy, U: Copy, V: Copy, W: Copy>(__args: T, __args_2: _Args1) -> _Ret
    where
        _Ret: New<U, V>,
        T: Invoke_2<_Args1, U, *mut W, _Args1, 0, (), 0>,
    {
        <_Ret as New<U, V>>::new(<T as Invoke_2<_Args1, U, *mut W, _Args1, 0, (), 0>>::__invoke(__args, __args_2))
    }
}

impl __invoke_void_return_wrapper<i32> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_i32_ref<T: Copy>(__args: *mut T, __args_2: i32, __args_3: i32, __args_4: *mut bool) -> i32
    where
        T: run_wasm_unittest::Call,
    {
        __invoke_i32_ref::<T>(__args, __args_2, __args_3, __args_4) as i32
    }
}

impl __invoke_void_return_wrapper<isize> {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn __call_test_fast_api_calls_string_closure<T: Copy>(__args: *mut T) -> isize
    where
        T: selftest_selection::Call<i32, 0>,
    {
        __invoke_3::<T, i32, 0>(__args) as isize
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_isize_ref<T: Copy>(
        __args: *mut T,
        __args_2: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize
    where
        T: run_wasm_unittest::Call_2,
    {
        __invoke_isize::<T>(__args, __args_2, __args_3, __args_4) as isize
    }
}

impl<T: Copy> __invoke_void_return_wrapper<vector<T, allocator<T>>> {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn __call_ref_3<U: Copy>(ret: *mut vector<T, allocator<T>>, __args: *mut U)
    where
        U: selftest_command::Call<vector<T, allocator<T>>>,
    {
        __invoke_ref::<vector<T, allocator<T>>, U>(ret, __args);
    }
}

impl __invoke_void_return_wrapper<usize> {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn __call_test_fast_api_calls_string_closure<T: Copy>(__args: *mut T) -> usize
    where
        T: selftest_selection::Call<i32, 0>,
    {
        __invoke_3::<T, i32, 0>(__args) as usize
    }
}

#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<TNode<HeapObject>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_ref_4<T: Copy>(__args: *mut T) -> TNode<HeapObject>
    where
        T: selftest_selection::Call<CodeAssemblerCheckedNode<Object, true>, 0>,
    {
        <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut __invoke_3::<
            T,
            CodeAssemblerCheckedNode<Object, true>,
            0,
        >(__args))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_context<T: Copy>(
        __args: *mut T,
        __args_2: TNode<Context>,
        __args_3: TNode<HeapObject>,
    ) -> TNode<HeapObject>
    where
        T: tunable::Call<TNode<Context>, TNode<HeapObject>, CodeAssemblerCheckedNode<Object, true>>,
    {
        <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut __invoke_ref_3::<
            T,
            TNode<Context>,
            TNode<HeapObject>,
            CodeAssemblerCheckedNode<Object, true>,
        >(__args, __args_2, __args_3))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __invoke_void_return_wrapper<TNode<T>> {
    #[inline]
    pub unsafe fn __call_ref_5<U: Copy, V: Copy>(__args: *mut U) -> TNode<T>
    where
        TNode<T>: New<TNode<V>, V>,
        U: selftest_selection::Call<TNode<V>, 0>,
    {
        <TNode<T> as New<TNode<V>, V>>::new(__invoke_3::<U, TNode<V>, 0>(__args))
    }
}

#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<TNode<Object>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_smi<T: Copy, U: Copy>(
        __args: *mut T,
        __args_2: TNode<Smi>,
        __args_3: TNode<Smi>,
        __args_4: *mut TypedCodeAssemblerVariable<Smi>,
    ) -> TNode<Object>
    where
        TNode<Object>: New<TNode<U>, U>,
        T: phase::Call<TNode<Smi>, TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, TNode<U>>,
    {
        <TNode<Object> as New<TNode<U>, U>>::new(__invoke_9::<
            T,
            TNode<Smi>,
            TNode<Smi>,
            *mut TypedCodeAssemblerVariable<Smi>,
            TNode<U>,
        >(__args, __args_2, __args_3, __args_4))
    }
}

#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<TNode<UnionHeapNumberBigInt>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_ref_4<T: Copy>(__args: *mut T) -> TNode<UnionHeapNumberBigInt>
    where
        T: selftest_selection::Call<CodeAssemblerCheckedNode<Object, true>, 0>,
    {
        <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut __invoke_3::<
            T,
            CodeAssemblerCheckedNode<Object, true>,
            0,
        >(__args))
    }
}

#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<TNodeNumber> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_ref_4<T: Copy>(__args: *mut T) -> TNodeNumber
    where
        T: selftest_selection::Call<CodeAssemblerCheckedNode<Object, true>, 0>,
    {
        <CodeAssemblerCheckedNode<Object, true>>::to_number_t_node(&mut __invoke_3::<
            T,
            CodeAssemblerCheckedNode<Object, true>,
            0,
        >(__args))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_smi<const N: u8, const M: i32>(
        __args: *mut UnaryOpAssemblerImplIncrementOrDecrementClosure<N>,
        __args_2: TNode<Smi>,
        __args_3: *mut TypedCodeAssemblerVariable<Smi>,
        __args_4: *mut CodeAssemblerLabel,
        __args_5: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNodeNumber {
        TNodeNumber::from_t_node_smi(__invoke_ref_2::<
            UnaryOpAssemblerImplIncrementOrDecrementClosure<N>,
            TNode<Smi>,
            *mut TypedCodeAssemblerVariable<Smi>,
            *mut CodeAssemblerLabel,
            *mut TypedCodeAssemblerVariable<Float64T>,
            TNode<Smi>,
            M,
        >(__args, __args_2, __args_3, __args_4, __args_5))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeVoidReturnWrapperVoid {
    pub _empty: u8,
}

impl InvokeVoidReturnWrapperVoid {
    #[inline]
    pub unsafe fn __call_void<T: Copy, U: Copy>(__args: T)
    where
        T: Invoke_12<*mut U>,
    {
        <T as Invoke_12<*mut U>>::__invoke(__args);
    }

    #[inline]
    pub unsafe fn __call_ref<T: Copy, _Args1: Copy, _Args2: Copy>(__args: *mut T, __args_2: _Args1, __args_3: _Args2)
    where
        T: scope::Call<_Args1, _Args2>,
    {
        __invoke_ref_5::<T, _Args1, _Args2>(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call<T: Copy, U: Copy, V: Copy, _Args1: Copy, W: Copy>(__args: T, __args_2: U)
    where
        T: Invoke_13<U, *mut V, _Args1, W>,
    {
        <T as Invoke_13<U, *mut V, _Args1, W>>::__invoke(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_move<T: Copy, _Args1: Copy, U: Copy, V: Copy>(__args: *mut T, __args_2: _Args1)
    where
        T: Call_2<U>,
        U: New<_Args1, V>,
    {
        __invoke_ref_move::<T, _Args1, U, V>(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_true<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, U: Copy>(
        __args: T,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: _Args3,
        __args_5: _Args4,
    ) where
        T: Invoke_16<_Args1, _Args2, _Args3, _Args4, *mut U>,
    {
        <T as Invoke_16<_Args1, _Args2, _Args3, _Args4, *mut U>>::__invoke(
            __args, __args_2, __args_3, __args_4, __args_5,
        );
    }

    #[inline]
    pub unsafe fn __call_2<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy>(
        __args: *mut T,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: _Args3,
    ) where
        T: builtins_collections_gen::Call<_Args1, _Args2, _Args3>,
    {
        __invoke_7::<T, _Args1, _Args2, _Args3>(__args, __args_2, __args_3, __args_4);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_name<T: Copy>(__args: *mut T, __args_2: TNode<Name>, __args_3: *mut function_2<TNode<Object>>)
    where
        T: builtins_internal_gen::Call_2,
    {
        __invoke_fn_function::<T>(__args, __args_2, __args_3);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_js_any_not_smi_ref<T: Copy, U: Copy>(
        __args: *mut T,
        __args_2: TNode<UnionBigInt_2>,
        __args_3: TNode<UnionBigInt_2>,
        __args_4: TNode<Map>,
        __args_5: TNode<Int32T>,
        __args_6: TNode<U>,
        __args_7: *mut CodeAssemblerLabel,
        __args_8: *mut CodeAssemblerLabel,
    ) where
        T: builtins_internal_gen::Call<U>,
    {
        __invoke_js_any_not_smi_ref::<T, U>(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
        );
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_js_any_not_smi_has_property_closure<T: Copy, U: Copy>(
        __args: *mut T,
        __args_2: TNode<UnionBigInt_2>,
        __args_3: TNode<UnionBigInt_2>,
        __args_4: TNode<Map>,
        __args_5: TNode<Int32T>,
        __args_6: TNode<U>,
        __args_7: *mut CodeAssemblerLabel,
        __args_8: *mut CodeAssemblerLabel,
    ) where
        T: code_stub_assembler::Call_2<U>,
    {
        __invoke_js_any_not_smi_has_property_closure::<T, U>(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __call_variable_mode<T: Copy>(
        __args: *mut T,
        __args_2: VariableMode,
        __args_3: Handle<String>,
        __args_4: Handle<Object>,
    ) where
        T: debug_interface::Call,
    {
        __invoke_string::<T>(__args, __args_2, __args_3, __args_4);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_move_2<T: Copy, _Args1: Copy>(__args: *mut T, __args_2: *mut _Args1)
    where
        _Args1: rt::Destroy + ConstructCopy<*mut _Args1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        T: api_wasm_unittest::Call<_Args1>,
    {
        __invoke_ref_move_3::<T, _Args1>(__args, __args_2);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_native_module<T: Copy, U: Copy>(__args: *mut T, __args_2: U)
    where
        T: compilation_cache_unittest::Call,
        shared_ptr<NativeModule>: modules_fuzztest::New<U, false, (), (), (), false>,
    {
        __invoke_ref_native_module::<T, U>(__args, __args_2);
    }
}

#[inline]
pub unsafe fn __invoke_r_3<T: Copy, U: Copy, _Ret: Copy, V: Copy, _Args1: Copy, W: Copy, const N: i32>(
    __args: T,
    __args_2: U,
) -> _Ret
where
    T: Invoke_2<U, _Ret, *mut V, _Args1, 0, W, N>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_3::<T, U, V, _Args1, W, N>(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r<T: Copy, _Ret: Copy, U: Copy>(__args: T) -> _Ret
where
    T: Invoke_4<_Ret, *mut U, 0>,
{
    __invoke_void_return_wrapper::<_Ret>::__call::<T, U>(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_r_ref<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, _Ret: Copy>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
) -> _Ret
where
    T: phase::Call<_Args1, _Args2, _Args3, _Ret>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_ref::<T, _Args1, _Args2, _Args3>(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_ref_2<T: Copy, U: Copy, V: Copy, _Ret: Copy, W: Copy, _Args1: Copy, _Args2: Copy>(
    __args: T,
    __args_2: U,
    __args_3: V,
) -> _Ret
where
    T: Invoke<U, V, _Ret, *mut W, _Args1, _Args2, 0, 0, 0, 0, 0, 0>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_ref_2::<T, U, V, W, _Args1, _Args2>(__args, __args_2, __args_3)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_2<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, _Ret: Copy>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) -> _Ret
where
    T: unary_op_assembler::Call<_Args1, _Args2, _Args3, _Args4, _Ret, 0>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_2::<T, _Args1, _Args2, _Args3, _Args4>(
        __args, __args_2, __args_3, __args_4, __args_5,
    )
}

pub trait InvokeR<_Args1, _Args2, _Args3, _Args4, _Ret, const N: i32>: Sized {
    unsafe fn __invoke_r(__args: Self, __args_2: _Args1, __args_3: _Args2, __args_4: _Args3, __args_5: _Args4) -> _Ret;
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_r_i32<T: Copy>(__args: *mut T, __args_2: i32, __args_3: i32, __args_4: *mut bool) -> i32
where
    T: run_wasm_unittest::Call,
{
    __invoke_void_return_wrapper::<i32>::__call_i32_ref::<T>(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "cctest")]
#[inline]
pub unsafe fn __invoke_r_isize_test_fast_api_calls_string_closure<T: Copy>(__args: *mut T) -> isize
where
    T: selftest_selection::Call<i32, 0>,
{
    __invoke_void_return_wrapper::<isize>::__call_test_fast_api_calls_string_closure::<T>(__args)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_r_isize_ref<T: Copy>(
    __args: *mut T,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize
where
    T: run_wasm_unittest::Call_2,
{
    __invoke_void_return_wrapper::<isize>::__call_isize_ref::<T>(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_r_move<_Ret: Copy, T: Copy, _Args1: Copy>(ret: *mut _Ret, __args: *mut T, __args_2: _Args1)
where
    T: intl_objects::Call<_Ret, _Args1>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_move::<T, _Args1>(ret, __args, __args_2);
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __invoke_r_vector<T: Copy, U: Copy>(ret: *mut vector<T, allocator<T>>, __args: *mut U)
where
    U: selftest_command::Call<vector<T, allocator<T>>>,
{
    __invoke_void_return_wrapper::<vector<T, allocator<T>>>::__call_ref_3::<U>(ret, __args);
}

#[cfg(feature = "cctest")]
#[inline]
pub unsafe fn __invoke_r_usize<T: Copy>(__args: *mut T) -> usize
where
    T: selftest_selection::Call<i32, 0>,
{
    __invoke_void_return_wrapper::<usize>::__call_test_fast_api_calls_string_closure::<T>(__args)
}

#[inline]
pub unsafe fn __invoke_r_move_2<T: Copy, _Args1: Copy, _Ret: Copy, U: Copy, V: Copy, W: Copy>(
    __args: T,
    __args_2: _Args1,
) -> _Ret
where
    _Ret: New<U, V>,
    T: Invoke_2<_Args1, U, *mut W, _Args1, 0, (), 0>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_move_2::<T, _Args1, U, V, W>(__args, __args_2)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_heap_object_ref<T: Copy>(__args: *mut T) -> TNode<HeapObject>
where
    T: selftest_selection::Call<CodeAssemblerCheckedNode<Object, true>, 0>,
{
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__call_ref_4::<T>(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_r_t_node<T: Copy, U: Copy, V: Copy>(__args: *mut T) -> TNode<U>
where
    TNode<U>: New<TNode<V>, V>,
    T: selftest_selection::Call<TNode<V>, 0>,
{
    __invoke_void_return_wrapper::<TNode<U>>::__call_ref_5::<T, V>(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_heap_object_context<T: Copy>(
    __args: *mut T,
    __args_2: TNode<Context>,
    __args_3: TNode<HeapObject>,
) -> TNode<HeapObject>
where
    T: tunable::Call<TNode<Context>, TNode<HeapObject>, CodeAssemblerCheckedNode<Object, true>>,
{
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__call_context::<T>(__args, __args_2, __args_3)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_object<T: Copy, U: Copy>(
    __args: *mut T,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: *mut TypedCodeAssemblerVariable<Smi>,
) -> TNode<Object>
where
    TNode<Object>: New<TNode<U>, U>,
    T: phase::Call<TNode<Smi>, TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, TNode<U>>,
{
    __invoke_void_return_wrapper::<TNode<Object>>::__call_smi::<T, U>(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_js_any<T: Copy>(__args: *mut T) -> TNode<UnionHeapNumberBigInt>
where
    T: selftest_selection::Call<CodeAssemblerCheckedNode<Object, true>, 0>,
{
    __invoke_void_return_wrapper::<TNode<UnionHeapNumberBigInt>>::__call_ref_4::<T>(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_number_ref<T: Copy>(__args: *mut T) -> TNodeNumber
where
    T: selftest_selection::Call<CodeAssemblerCheckedNode<Object, true>, 0>,
{
    __invoke_void_return_wrapper::<TNodeNumber>::__call_ref_4::<T>(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_number_increment_or_decrement_closure<const N: u8, const M: i32>(
    __args: *mut UnaryOpAssemblerImplIncrementOrDecrementClosure<N>,
    __args_2: TNode<Smi>,
    __args_3: *mut TypedCodeAssemblerVariable<Smi>,
    __args_4: *mut CodeAssemblerLabel,
    __args_5: *mut TypedCodeAssemblerVariable<Float64T>,
) -> TNodeNumber {
    __invoke_void_return_wrapper::<TNodeNumber>::__call_smi::<N, M>(__args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __invoke_r_void<T: Copy, U: Copy>(__args: T)
where
    T: Invoke_12<*mut U>,
{
    InvokeVoidReturnWrapperVoid::__call_void::<T, U>(__args);
}

#[inline]
pub unsafe fn __invoke_r_void_ref_2<T: Copy, _Args1: Copy, _Args2: Copy>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
) where
    T: scope::Call<_Args1, _Args2>,
{
    InvokeVoidReturnWrapperVoid::__call_ref::<T, _Args1, _Args2>(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_3<T: Copy, U: Copy, V: Copy, _Args1: Copy, W: Copy>(__args: T, __args_2: U)
where
    T: Invoke_13<U, *mut V, _Args1, W>,
{
    InvokeVoidReturnWrapperVoid::__call::<T, U, V, _Args1, W>(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_move<T: Copy, _Args1: Copy, U: Copy, V: Copy>(__args: *mut T, __args_2: _Args1)
where
    T: Call_2<U>,
    U: New<_Args1, V>,
{
    InvokeVoidReturnWrapperVoid::__call_move::<T, _Args1, U, V>(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_2<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, U: Copy>(
    __args: T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) where
    T: Invoke_16<_Args1, _Args2, _Args3, _Args4, *mut U>,
{
    InvokeVoidReturnWrapperVoid::__call_true::<T, _Args1, _Args2, _Args3, _Args4, U>(
        __args, __args_2, __args_3, __args_4, __args_5,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_ref<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
) where
    T: builtins_collections_gen::Call<_Args1, _Args2, _Args3>,
{
    InvokeVoidReturnWrapperVoid::__call_2::<T, _Args1, _Args2, _Args3>(__args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_void_ref_name<T: Copy>(
    __args: *mut T,
    __args_2: TNode<Name>,
    __args_3: *mut function_2<TNode<Object>>,
) where
    T: builtins_internal_gen::Call_2,
{
    InvokeVoidReturnWrapperVoid::__call_name::<T>(__args, __args_2, __args_3);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_void_map_ref<T: Copy, U: Copy>(
    __args: *mut T,
    __args_2: TNode<UnionBigInt_2>,
    __args_3: TNode<UnionBigInt_2>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<U>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) where
    T: builtins_internal_gen::Call<U>,
{
    InvokeVoidReturnWrapperVoid::__call_js_any_not_smi_ref::<T, U>(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_void_map_has_property_closure<T: Copy, U: Copy>(
    __args: *mut T,
    __args_2: TNode<UnionBigInt_2>,
    __args_3: TNode<UnionBigInt_2>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<U>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) where
    T: code_stub_assembler::Call_2<U>,
{
    InvokeVoidReturnWrapperVoid::__call_js_any_not_smi_has_property_closure::<T, U>(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_r_void_object<T: Copy>(
    __args: *mut T,
    __args_2: VariableMode,
    __args_3: Handle<String>,
    __args_4: Handle<Object>,
) where
    T: debug_interface::Call,
{
    InvokeVoidReturnWrapperVoid::__call_variable_mode::<T>(__args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_r_void_move_2<T: Copy, _Args1: Copy>(__args: *mut T, __args_2: *mut _Args1)
where
    _Args1: rt::Destroy + ConstructCopy<*mut _Args1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    T: api_wasm_unittest::Call<_Args1>,
{
    InvokeVoidReturnWrapperVoid::__call_move_2::<T, _Args1>(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_r_void_native_module<T: Copy, U: Copy>(__args: *mut T, __args_2: U)
where
    T: compilation_cache_unittest::Call,
    shared_ptr<NativeModule>: modules_fuzztest::New<U, false, (), (), (), false>,
{
    InvokeVoidReturnWrapperVoid::__call_native_module::<T, U>(__args, __args_2);
}

#[cfg(feature = "unittests")]
impl InvokeR<i32, isize, f32, f64, f64, 0> for *mut CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure {
    #[inline(always)]
    unsafe fn __invoke_r(__args: Self, __args_2: i32, __args_3: isize, __args_4: f32, __args_5: f64) -> f64 {
        __invoke_r_2::<CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure, i32, isize, f32, f64, f64>(
            __args, __args_2, __args_3, __args_4, __args_5,
        )
    }
}

#[cfg(feature = "builtins")]
impl
    InvokeR<
        TNode<Smi>,
        *mut TypedCodeAssemblerVariable<Smi>,
        *mut CodeAssemblerLabel,
        *mut TypedCodeAssemblerVariable<Float64T>,
        TNodeNumber,
        0,
    > for *mut UnaryOpAssemblerImplNegateClosure
{
    #[inline(always)]
    unsafe fn __invoke_r(
        __args: Self,
        __args_2: TNode<Smi>,
        __args_3: *mut TypedCodeAssemblerVariable<Smi>,
        __args_4: *mut CodeAssemblerLabel,
        __args_5: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNodeNumber {
        __invoke_r_2::<
            UnaryOpAssemblerImplNegateClosure,
            TNode<Smi>,
            *mut TypedCodeAssemblerVariable<Smi>,
            *mut CodeAssemblerLabel,
            *mut TypedCodeAssemblerVariable<Float64T>,
            TNodeNumber,
        >(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[cfg(feature = "builtins")]
impl<const N: u8, const M: i32>
    InvokeR<
        TNode<Smi>,
        *mut TypedCodeAssemblerVariable<Smi>,
        *mut CodeAssemblerLabel,
        *mut TypedCodeAssemblerVariable<Float64T>,
        TNodeNumber,
        M,
    > for *mut UnaryOpAssemblerImplIncrementOrDecrementClosure<N>
{
    #[inline(always)]
    unsafe fn __invoke_r(
        __args: Self,
        __args_2: TNode<Smi>,
        __args_3: *mut TypedCodeAssemblerVariable<Smi>,
        __args_4: *mut CodeAssemblerLabel,
        __args_5: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNodeNumber {
        __invoke_r_number_increment_or_decrement_closure::<N, M>(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

pub trait IsSameV_8: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_2: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_7: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_6: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_5: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_9: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_4: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_3: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

pub trait IsSameV_10: Sized {
    unsafe fn value() -> &'static rt::Const<bool>;
}

#[cfg(feature = "unittests")]
impl IsSameV_8 for OpMaskT1294784892869017682 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_C0_A11F8_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_2 for OpMaskT1294784892869017682 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A11F8_A11F8_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV for OpMaskT1294784892869017682 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B11F8_A11F8_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_7 for OpMaskT1294784892869017682 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_D0_A11F8_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_6 for OpMaskT1294784892869017682 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A1_A11F8_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_5 for OpMaskT1294784892869017682 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_C1_A11F8_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_9 for OpMaskT1294784892869017682 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B0_A11F8_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_4 for OpMaskT1294784892869017682 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B0100_A11F8_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_3 for OpMaskT1294784892869017682 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_D0100_A11F8_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_10 for OpMaskT1294784892869017682 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A0_A11F8_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_8 for OpMaskT282574488338514 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_C0_C1_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_2 for OpMaskT282574488338514 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A11F8_C1_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV for OpMaskT282574488338514 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B11F8_C1_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_7 for OpMaskT282574488338514 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_D0_C1_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_6 for OpMaskT282574488338514 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A1_C1_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_5 for OpMaskT282574488338514 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_C1_C1_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_9 for OpMaskT282574488338514 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B0_C1_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_4 for OpMaskT282574488338514 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B0100_C1_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_3 for OpMaskT282574488338514 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_D0100_C1_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_10 for OpMaskT282574488338514 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A0_C1_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_8 for OpMaskT4294967378MyFakeOp {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_C0_B0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_2 for OpMaskT4294967378MyFakeOp {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A11F8_B0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV for OpMaskT4294967378MyFakeOp {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B11F8_B0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_7 for OpMaskT4294967378MyFakeOp {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_D0_B0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_6 for OpMaskT4294967378MyFakeOp {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A1_B0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_5 for OpMaskT4294967378MyFakeOp {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_C1_B0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_9 for OpMaskT4294967378MyFakeOp {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B0_B0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_4 for OpMaskT4294967378MyFakeOp {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B0100_B0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_3 for OpMaskT4294967378MyFakeOp {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_D0100_B0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_10 for OpMaskT4294967378MyFakeOp {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A0_B0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_8 for OpMaskT72057598332895314 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_C0_B0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_2 for OpMaskT72057598332895314 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A11F8_B0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV for OpMaskT72057598332895314 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B11F8_B0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_7 for OpMaskT72057598332895314 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_D0_B0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_6 for OpMaskT72057598332895314 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A1_B0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_5 for OpMaskT72057598332895314 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_C1_B0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_9 for OpMaskT72057598332895314 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B0_B0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_4 for OpMaskT72057598332895314 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B0100_B0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_3 for OpMaskT72057598332895314 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_D0100_B0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_10 for OpMaskT72057598332895314 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A0_B0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_8 for OpMaskT72077350887489618 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_C0_D0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_2 for OpMaskT72077350887489618 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A11F8_D0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV for OpMaskT72077350887489618 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B11F8_D0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_7 for OpMaskT72077350887489618 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_D0_D0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_6 for OpMaskT72077350887489618 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A1_D0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_5 for OpMaskT72077350887489618 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_C1_D0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_9 for OpMaskT72077350887489618 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B0_D0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_4 for OpMaskT72077350887489618 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B0100_D0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_3 for OpMaskT72077350887489618 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_D0100_D0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_10 for OpMaskT72077350887489618 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A0_D0100_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_8 for OpMaskT82_18446744069414584575 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_C0_A0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_2 for OpMaskT82_18446744069414584575 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A11F8_A0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV for OpMaskT82_18446744069414584575 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B11F8_A0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_7 for OpMaskT82_18446744069414584575 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_D0_A0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_6 for OpMaskT82_18446744069414584575 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A1_A0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_5 for OpMaskT82_18446744069414584575 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_C1_A0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_9 for OpMaskT82_18446744069414584575 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B0_A0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_4 for OpMaskT82_18446744069414584575 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B0100_A0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_3 for OpMaskT82_18446744069414584575 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_D0100_A0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_10 for OpMaskT82_18446744069414584575 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A0_A0_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_8 for () {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_C0_VOID_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_2 for () {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A11_F8_VOID_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV for () {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B11_F8_VOID_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_7 for () {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_D0_VOID_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_6 for () {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A1_VOID_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_5 for () {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_C1_VOID_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_9 for () {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B0_VOID_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_4 for () {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_B0100_VOID_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_3 for () {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_D0100_VOID_STATIC }
}

#[cfg(feature = "unittests")]
impl IsSameV_10 for () {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<bool> { &IS_SAME_V_A0_VOID_STATIC }
}

pub unsafe fn __as_transparent<_ArgumentType: Copy, T: Copy>(
    p1: __map_value_compare<_ArgumentType, pair<_ArgumentType, T>, less<_ArgumentType>>,
) -> __map_value_compare<_ArgumentType, pair<_ArgumentType, T>, functional::LessVoid> {
    __map_value_compare::new()
}

pub trait AsTransparent<T, _ArgumentType>: Sized {
    unsafe fn __as_transparent(p1: Self) -> T;
}

pub unsafe fn __as_transparent_less<_ArgumentType: Copy>(p1: less<_ArgumentType>) -> functional::LessVoid {
    rt::zeroed!(functional::LessVoid)
}

impl<_ArgumentType: Copy, T: Copy>
    AsTransparent<__map_value_compare<_ArgumentType, pair<_ArgumentType, T>, functional::LessVoid>, _ArgumentType>
    for __map_value_compare<_ArgumentType, pair<_ArgumentType, T>, less<_ArgumentType>>
{
    #[inline(always)]
    unsafe fn __as_transparent(
        p1: Self,
    ) -> __map_value_compare<_ArgumentType, pair<_ArgumentType, T>, functional::LessVoid> {
        __as_transparent::<_ArgumentType, T>(p1)
    }
}

impl<_ArgumentType: Copy> AsTransparent<functional::LessVoid, _ArgumentType> for less<_ArgumentType> {
    #[inline(always)]
    unsafe fn __as_transparent(p1: Self) -> functional::LessVoid { __as_transparent_less::<_ArgumentType>(p1) }
}

#[inline]
pub unsafe fn __to_unsigned_like_i32(__x: i32) -> u32 { __x as u32 }

#[inline]
pub unsafe fn __to_unsigned_like(__x: isize) -> usize { __x as usize }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __type_list<_Types0, _Types1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1)>,
}

#[cfg(feature = "v8")]
pub type TypeListBool = __type_list<shared_ptr<NativeModule>, bool>;

pub type TypeListString = __type_list<usize, basic_string<i8>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __type_list_2<_Types0, _Types1, _Types2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
}

#[cfg(feature = "shell")]
pub type TypeListMessage = __type_list_2<Global<Promise>, Global<Message>, Global<Value>>;

#[cfg(feature = "builtins")]
pub type TypeListIntPtrT = __type_list_2<TNode<UnionHeapNumberBigInt>, TNode<IntPtrT>, TNode<IntPtrT>>;

#[cfg(feature = "builtins")]
pub type TypeListMap = __type_list<TNode<UnionHeapNumberBigInt>, TNode<Map>>;
