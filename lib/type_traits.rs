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

use crate::include::v8_maybe::Dtor;
use crate::lib::{algorithm, functional, tuple};
use crate::lib::algorithm::{
    CallWithContext, CallWithOps, Eq, FindGenericClosure, InvokeBasePage, InvokeCachedScript, InvokeEffectHandler,
    InvokeEntryValue, InvokeMutateClosure, InvokeMutateClosureMut, InvokeOpIndex, InvokeString, InvokeUseInterval,
};
use crate::lib::array::array;
use crate::lib::functional::{InvokeDumpClosure, LessVoid, less};
use crate::lib::map::__map_value_compare;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::tree::AsTransparent;
use crate::lib::tuple::{InvokeGetArgumentValuesAsTupleClosure, TupleI32, tuple_12, tuple_1_2, tuple_6, tuple_7};
use crate::lib::utility::{PairU8SpanU8, pair};
use crate::lib::vector::vector;
use crate::src::base::iterator;
use crate::src::base::string_format::{FormattedStringPart, FormattedStringPartI8};
use crate::src::baseline::baseline_compiler;
use crate::src::common::globals::VariableMode;
use crate::src::objects::js_weak_refs;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::StdFunctionAdaptor;
use std::marker::PhantomData;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::copies::lib::type_traits::__invoke_benchmark_reporter_run;
#[cfg(feature = "benchmarks")]
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::BenchmarkReporterRun;
#[cfg(feature = "builtins")]
use crate::src::ic::unary_op_assembler::{
    UnaryOpAssemblerImplIncrementOrDecrementClosure, UnaryOpAssemblerImplNegateClosure,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::selftest_selection::UngeneratedKind;
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::type_traits::{
    __invoke_binding, __invoke_builtin_function, __invoke_known_key, __invoke_param_spec, __invoke_statement,
    __invoke_str, __invoke_ungenerated_kind, __invoke_variable,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::{BuilderSlot, Variable};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::BuiltinFunction;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::ParamSpec;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::Binding;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::members::ClassMemberPlanMember;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ActionAdaptor;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::TestSuiteRunClosure;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::lib::format::SubstituteArgIdClosure;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::lib::type_traits::__invoke_rtf80_substitute_arg_id_closure;
#[cfg(feature = "unittests")]
use crate::lib::tuple::TupleI8Variant;
#[cfg(feature = "unittests")]
use crate::lib::utility::PairU8SpanTestObject;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::operations::{A0, A11F8, B0, B0100, C1, D0100};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::opmask_unittest::{
    IsSameV, IsSameV_10, IsSameV_2, IsSameV_3, IsSameV_4, IsSameV_5, IsSameV_6, IsSameV_7, IsSameV_8, IsSameV_9,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::TupleI8;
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
    IS_SAME_V_D0_D0100_STATIC, IS_SAME_V_D0_VOID_STATIC, __invoke_allocated_operand, __invoke_i32_pair,
    __invoke_location_operand, __invoke_regexp, __invoke_wasm_code, __invoke_wasm_code_2,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::c_wasm_entry_unittest::CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::register_absl_fuzzing_mocks;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImplInput;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prog::Prog;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::re2::RE2;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::MemoryRange;
#[cfg(feature = "v8")]
use crate::lib::functional::{InvokeMember, __bind_front_t, __perfect_forward_impl};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::TemporalError;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err,
Ok};
#[cfg(feature = "v8")]
use crate::lib::tuple::{
    Invoke2Registers, Invoke3Registers, InvokeBuiltinStringPrototypeCharCodeOrCodePointAtMode, InvokeRegister,
    InvokeWithArgs,
};
#[cfg(feature = "v8")]
use crate::lib::utility::PairU8SpanDomainDispatcher;
#[cfg(feature = "v8")]
use crate::lib::variant::{DestroyClosure, __alt, __traits};
#[cfg(feature = "v8")]
use crate::src::api::api::New;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::TurbofanCompilationJob;
#[cfg(feature = "v8")]
use crate::src::codegen::label::Label;
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::TNode;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::Register;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::RpoNumber;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::{LifetimePosition, LiveRange, SpillRange, UseInterval, UsePosition};
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{JSFunctionRef, MapRef};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{EffectHandler, SwitchOpCase};
#[cfg(feature = "v8")]
use crate::src::copies::lib::type_traits;
#[cfg(feature = "v8")]
use crate::src::copies::lib::type_traits::{
    __invoke_base_page, __invoke_bool, __invoke_callback_data, __invoke_callback_data_2, __invoke_cluster,
    __invoke_entry_value, __invoke_fn_checked_internalized_string, __invoke_fn_deoptimize_reason,
    __invoke_fn_fn_register, __invoke_fn_fn_register_snapshot, __invoke_fn_function_entry_stack_check,
    __invoke_fn_maglev_assembler_i32, __invoke_fn_maglev_assembler_i32_2, __invoke_fn_maglev_assembler_register,
    __invoke_fn_maglev_assembler_zone_label_ref, __invoke_fn_object_conversion,
    __invoke_fn_reduce_interrupt_budget_type, __invoke_fn_register, __invoke_fn_register_load_context_slot,
    __invoke_fn_register_register, __invoke_fn_register_snapshot_migrate_map_if_needed,
    __invoke_fn_register_snapshot_register, __invoke_fn_register_snapshot_zone_label_ref,
    __invoke_fn_register_snapshot_zone_label_ref_2, __invoke_fn_zone_label_ref, __invoke_free_list_entry,
    __invoke_heap_snapshot, __invoke_large_page, __invoke_live_range, __invoke_maglev_loop_peel_info,
    __invoke_member_canonical_type, __invoke_member_canonical_value_type, __invoke_pooled_page,
    __invoke_pooled_virtual_memory, __invoke_rpo_number, __invoke_sample_info, __invoke_spill_range,
    __invoke_sweeping_state, __invoke_switch_op_case_closure, __invoke_u32_builtin_lookup_entry, __invoke_u32_usize,
    __invoke_u8_2, __invoke_u8_8, __invoke_use_position, __invoke_wasm_memory, __invoke_weak_script_handle,
};
#[cfg(feature = "v8")]
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, Handle};
#[cfg(feature = "v8")]
use crate::src::heap::local_heap;
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationObserverCounter;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::free_list::FreeListEntry;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_page::BasePage;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::sweeper::SweepingState;
#[cfg(feature = "v8")]
use crate::src::heap::gc_callbacks::{GCCallbacksCallbackData, GCCallbacksInSafepointCallbackData};
#[cfg(feature = "v8")]
use crate::src::heap::large_page::LargePage;
#[cfg(feature = "v8")]
use crate::src::heap::local_heap::{ExecuteMainThreadWhileParkedClosure, ExecuteWhileParkedClosure};
#[cfg(feature = "v8")]
use crate::src::heap::memory_pool::{PooledPage, PooledVirtualMemory};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::CachedScript;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_assembler::{MaglevAssembler, ValueIsCompressed, ZoneLabelRef};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_cse::HashNodeClosure;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_graph::MaglevLoopPeelInfo;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    BuiltinStringPrototypeCharCodeOrCodePointAtMode, CheckType, CheckValueEqualsString, CheckedInternalizedString,
    FunctionEntryStackCheck, LoadContextSlot, MigrateMapIfNeeded, Node, RegisterSnapshot,
    StoreContextSlotWithWriteBarrier, ToNumberOrNumeric, ValueNode,
};
#[cfg(feature = "v8")]
use crate::src::maglev::x64::maglev_ir_x64::ReduceInterruptBudgetType;
#[cfg(feature = "v8")]
use crate::src::objects::backing_store;
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Object, ObjectConversion};
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapSnapshot;
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{CpuProfile, CpuProfileSampleInfo};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::Tree;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_bytecodes::{
    BytecodeOperandNamesOperandSkipUntilOneOfMasked, BytecodeOperandNamesOperandSkipUntilOneOfMasked3,
    ForEachOperandClosure,
};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_code_generator::GetArgumentValuesAsTupleClosure;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_interpreter::RawMatchClosure_27;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
#[cfg(feature = "v8")]
use crate::src::snapshot::embedded::embedded_data::BuiltinLookupEntry;
#[cfg(feature = "v8")]
use crate::src::snapshot::sort_builtins::Cluster;
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::{CanonicalEquality, CanonicalType};
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::CatchCase;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::EntryValue;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_engine::WeakScriptHandle;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::WasmMemory;
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::StableSortClosure;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::FirstLessThan;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::NewWithZone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{InvokeClosure, InvokeR, function_2, function_3};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{ConstructWithInPlaceIndexT, NewWithInPlaceIndexTAndArgs, shared_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{ActionIgnoreArgs, ReturnActionImpl};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::experimental::redline::core_::builder::{KnownKey, PrivateName};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::{Local, MaybeLocal};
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
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{GenericConstructClosure, UnionAvailable, __copy_constructor, __move_constructor, __traits_4};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::{Float64T, Int32T, IntPtrT};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::backend::instruction::{AllocatedOperand, LocationOperand};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::code_assembler::{CodeAssemblerCheckedNode, CodeAssemblerLabel, TypedCodeAssemblerVariable};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::contexts::{Context, NativeContext};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_function::JSFunction;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_objects::JSReceiver;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_promise::JSPromise;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::{JSAny, JSAnyNotSmi, Number};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};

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

pub trait CallWithSeed<T, U, const N: usize, const M: i32>: Sized {
    unsafe fn call(this: *const Self, seed: T) -> U;
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_3<T>: Sized {
    unsafe fn call(ret: *mut T, this: *const Self);
}

pub trait Call<T, const N: u16>: Sized {
    unsafe fn call(this: *const Self) -> T;
}

pub trait CallWithArgsAndArgs<T, U, args_auto0, V, const N: u8, const M: u8, const K: i32>: Sized {
    unsafe fn call(this: *const Self, args: T) -> U;
}

pub trait CallWith2Ops_2<
    T,
    U,
    ops_auto0,
    ops_auto1,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: u8,
    const N2_2: u8,
    V,
>: Sized
{
    unsafe fn call(this: *const Self, ops: T, ops_2: U);
}

pub trait CallWithArgs<T, U>: Sized {
    unsafe fn call(this: *const Self, __args: T);
}

pub trait CallWithRet<T>: Sized {
    unsafe fn call(this: *const Self, ret_: T);
}

#[cfg(feature = "builtins")]
pub trait CallWithNativeContext: Sized {
    unsafe fn call(
        this: *const Self,
        native_context: TNode<NativeContext>,
        promise: TNode<JSPromise>,
        sync_iterator: TNode<JSReceiver>,
        if_exception: *mut CodeAssemblerLabel,
    );
}

#[cfg(feature = "builtins")]
pub trait CallWithKey: Sized {
    unsafe fn call(this: *const Self, key: TNode<Name>, value: *mut function_2<TNode<Object>>);
}

#[cfg(feature = "builtins")]
pub trait CallWithReceiver<T>: Sized {
    unsafe fn call(
        this: *const Self,
        receiver: TNode<JSAnyNotSmi>,
        holder: TNode<JSAnyNotSmi>,
        holder_map: TNode<Map>,
        holder_instance_type: TNode<Int32T>,
        index: TNode<T>,
        next_holder: *mut CodeAssemblerLabel,
        if_bailout: *mut CodeAssemblerLabel,
    );
}

#[cfg(feature = "builtins")]
pub trait CallWithReceiverHeapObject<T>: Sized {
    unsafe fn call(
        this: *const Self,
        receiver: TNode<HeapObject>,
        holder: TNode<HeapObject>,
        holder_map: TNode<Map>,
        holder_instance_type: TNode<Int32T>,
        index: TNode<T>,
        next_holder: *mut CodeAssemblerLabel,
        if_bailout: *mut CodeAssemblerLabel,
    );
}

pub trait CallWithAlt<T, __alt_auto, const N: i32, U, const M: i32, const K: usize>: Sized {
    unsafe fn call(this: *const Self, __alt: T);
}

pub trait CallWith3Args<
    T,
    U,
    V,
    W,
    _Args0,
    _Args1,
    _Args2,
    const N: u8,
    const M: u8,
    const K: u8,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
    X,
>: Sized
{
    unsafe fn call(this: *const Self, __args: T, __args_2: U, __args_3: V) -> W;
}

pub trait CallWithAs<T, U, as_auto0>: Sized {
    unsafe fn call(ret: *mut T, this: *const Self, as_: U);
}

pub trait CallWithStream<T, U, V, W>: Sized {
    unsafe fn call(this: *const Self, stream: T, graph: U, index: V) -> W;
}

pub trait CallWithIndex<T, U>: Sized {
    unsafe fn call(this: *const Self, index: T, offset: U);
}

#[cfg(feature = "v8")]
pub trait CallWithMode: Sized {
    unsafe fn call(this: *const Self, mode: VariableMode, p2: DirectHandle<String>, p3: DirectHandle<Object>);
}

pub trait CallWithOpts<T, U, const N: u16, V, W>: Sized {
    unsafe fn call(this: *const Self, opts: *const T) -> U;
}

pub trait CallWithNeedle<T, U, pair_auto>: Sized {
    unsafe fn call(this: *const Self, needle: *const T, pair: U) -> bool;
}

pub trait Call_5: Sized {
    unsafe fn call(this: *mut Self);
}

pub trait CallWithSmiValue<T, U, V, W, X, const N: i32>: Sized {
    unsafe fn call(this: *const Self, smi_value: T, var_feedback: U, do_float_op: V, var_float: W) -> X;
}

pub trait CallWith2Opts<T, U, V, const N: u16, W>: Sized {
    unsafe fn call(this: *const Self, opts: *const T, opts_2: *const U) -> V;
}

#[cfg(feature = "v8")]
pub trait CallWith3Opts<T>: Sized {
    unsafe fn call(
        this: *const Self,
        opts: *const CheckType,
        opts_2: *const InstanceType,
        opts_3: *const InstanceType,
    ) -> T;
}

pub trait CallWithTest<T, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>: Sized {
    unsafe fn call(this: T, test: U) -> V;
}

#[cfg(feature = "v8")]
pub trait CallWithTarget<T>: Sized {
    unsafe fn call(
        ret: *mut T,
        this: *const Self,
        target: JSFunctionRef,
        receiver: *mut ValueNode,
        callback: *mut ValueNode,
        this_arg: *mut ValueNode,
        index_int32: *mut ValueNode,
        next_index_int32: *mut ValueNode,
        original_length: *mut ValueNode,
    );
}

pub trait CallWithMin<T, U, V>: Sized {
    unsafe fn call(this: T, min: U, max: U) -> V;
}

pub trait CallWithValue<T, U>: Sized {
    unsafe fn call(ret: *mut T, this: *const Self, value: U);
}

pub trait CallWith3Ops<
    T,
    ops_auto0,
    ops_auto1,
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
    unsafe fn call(this: *const Self, ops: T, ops_2: ops_auto0, ops_3: ops_auto1);
}

pub trait CallWith4Args<T, U, args_auto2, args_auto3>: Sized {
    unsafe fn call(this: *const Self, args: T, args_2: U, args_3: args_auto2, args_4: args_auto3);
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
        this: *const Self,
        ops: ops_auto0,
        ops_2: ops_auto0,
        ops_3: ops_auto0,
        ops_4: ops_auto0,
        ops_5: ops_auto0,
        ops_6: ops_auto0,
    );
}

pub trait CallWith7Ops_2<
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
        this: *const Self,
        ops: ops_auto0,
        ops_2: ops_auto0,
        ops_3: ops_auto0,
        ops_4: ops_auto0,
        ops_5: ops_auto0,
        ops_6: ops_auto0,
        ops_7: ops_auto0,
    );
}

pub trait CallWith12Ops<T, U, V, ops_auto0, ops_auto1>: Sized {
    unsafe fn call(
        this: *const Self,
        ops: T,
        ops_2: T,
        ops_3: T,
        ops_4: U,
        ops_5: V,
        ops_6: V,
        ops_7: V,
        ops_8: V,
        ops_9: V,
        ops_10: V,
        ops_11: ops_auto0,
        ops_12: ops_auto1,
    );
}

#[cfg(feature = "v8")]
pub trait CallWith20Ops: Sized {
    unsafe fn call(
        this: *const Self,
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

pub trait CallWith2Ops<T, U, V, ops_auto0, ops_auto1>: Sized {
    unsafe fn call(ret: *mut T, this: *const Self, ops: U, ops_2: V);
}

pub trait CallWith4Ops<T, U, V, W, ops_auto0, ops_auto1, ops_auto3>: Sized {
    unsafe fn call(this: *const Self, ops: T, ops_2: U, ops_3: U, ops_4: V) -> W;
}

pub trait CallWith6Ops_2<T, U, V, ops_auto0>: Sized {
    unsafe fn call(
        this: *const Self,
        ops: ops_auto0,
        ops_2: ops_auto0,
        ops_3: ops_auto0,
        ops_4: ops_auto0,
        ops_5: ops_auto0,
        ops_6: ops_auto0,
    ) -> tuple_6<i16, i16, U, i32, V, V>;
}

pub trait CallWith7Ops<
    T,
    U,
    V,
    ops_auto0,
    const N: u8,
    const M: u8,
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
        this: *const Self,
        ops: ops_auto0,
        ops_2: ops_auto0,
        ops_3: ops_auto0,
        ops_4: ops_auto0,
        ops_5: ops_auto0,
        ops_6: ops_auto0,
        ops_7: ops_auto0,
    ) -> tuple_7<i16, i16, u16, U, i32, V, V>;
}

#[cfg(feature = "v8")]
pub trait CallWith12Ops_2<T>: Sized {
    unsafe fn call(
        this: *const Self,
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
    ) -> tuple_12<i16, u32, u32, i32, u32, T, T, T>;
}

pub trait CallWithUsize: Sized {
    unsafe fn call(this: *const Self, a: usize, b: usize) -> bool;
}

pub trait CallWithPrefix<T>: Sized {
    unsafe fn call(this: *const Self, prefix: *const T) -> bool;
}

pub trait CallWith2Args<T, U, V>: Sized {
    unsafe fn call(this: Self, args: T, args_2: U) -> V;
}

pub trait CallWithCompiledWasmModule<T>: Sized {
    unsafe fn call(this: *const Self, p1: *mut T);
}

#[cfg(feature = "unittests")]
pub trait CallWithModule: Sized {
    unsafe fn call(this: *const Self, module: shared_ptr<NativeModule>);
}

pub trait CallWithLhs: Sized {
    unsafe fn call(this: *const Self, lhs: u32, rhs: u32, trap: *mut bool) -> u32;
}

pub trait CallWithLhsUsize: Sized {
    unsafe fn call(this: *const Self, lhs: usize, rhs: usize, trap: *mut bool) -> usize;
}

pub trait CallWith16Inner<Inner0, T>: Sized {
    unsafe fn call(
        this: *const Self,
        inner: *mut Inner0,
        inner_2: *mut Inner0,
        inner_3: *mut Inner0,
        inner_4: *mut Inner0,
        inner_5: *mut Inner0,
        inner_6: *mut Inner0,
        inner_7: *mut Inner0,
        inner_8: *mut Inner0,
        inner_9: *mut Inner0,
        inner_10: *mut Inner0,
        inner_11: *mut Inner0,
        inner_12: *mut Inner0,
        inner_13: *mut Inner0,
        inner_14: *mut Inner0,
        inner_15: *mut Inner0,
        inner_16: *mut Inner0,
    ) -> T;
}

pub trait CallWith3Inner<T, U, V, W, inner_auto0, inner_auto1, inner_auto2>: Sized {
    unsafe fn call(ret: *mut T, this: *const Self, inner: U, inner_2: V, inner_3: W);
}

pub trait CallWith4Inner<T, U, V, W, X, inner_auto0, inner_auto1, inner_auto2, inner_auto3>: Sized {
    unsafe fn call(ret: *mut T, this: *const Self, inner: U, inner_2: V, inner_3: W, inner_4: X);
}

#[cfg(feature = "unittests")]
pub trait CallWithStringView: Sized {
    unsafe fn call(this: *const Self, p1: string_view, p2: optional<i32>, input: *mut FuzzTestFuzzerImplInput);
}

pub trait CallWithI8<T, U, _Tp>: Sized {
    unsafe fn call(this: Self, __t: T) -> U;
}

pub trait Call_4<T>: Sized {
    unsafe fn call(this: Self) -> T;
}

pub trait Call_6: Sized {
    unsafe fn call(this: Self);
}

pub trait CallWithArgsAndArgsIsolate<T, U>: Sized {
    unsafe fn call(this: Self, args: T) -> U;
}

#[inline]
pub unsafe fn __invoke_ref_7<T: Copy, U: Copy, V: Copy, const N: usize, const M: i32>(__args: *mut T, __args_2: U) -> V
where
    T: CallWithSeed<U, V, N, M>,
{
    <T as CallWithSeed<U, V, N, M>>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_with_arg_2<T: Copy>(__args: *mut T)
where
    T: Call_2,
{
    <T as Call_2>::call(__args);
}

#[inline]
pub unsafe fn __invoke_with_arg_5<T: Copy, U: Copy>(ret: *mut T, __args: *mut U)
where
    U: Call_3<T>,
{
    <U as Call_3<T>>::call(ret, __args);
}

#[inline]
pub unsafe fn __invoke_with_arg<T: Copy, U: Copy, const N: u16>(__args: *mut T) -> U
where
    T: Call<U, N>,
{
    <T as Call<U, N>>::call(__args)
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __invoke_private_name_ref(
    __args: impl Fn(*const PrivateName) -> bool + Copy,
    __args_2: *mut PrivateName,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_ref_2<T: Copy, U: Copy, V: Copy, W: Copy>(__args: *mut T, __args_2: U, __args_3: V) -> W
where
    T: CallWithContext<U, V, W>,
{
    <T as CallWithContext<U, V, W>>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_closure_8(__args: impl Fn(usize) -> bool + Copy, __args_2: usize) -> bool { __args(__args_2) }

#[inline]
pub unsafe fn __invoke_string_2(__args: impl Fn(*const string) -> bool + Copy, __args_2: *const string) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_string_ref(__args: impl Fn(*const string) -> bool + Copy, __args_2: *mut string) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_closure_3(__args: impl Fn(u32) -> bool + Copy, __args_2: u32) -> bool { __args(__args_2) }

#[inline]
pub unsafe fn __invoke_ref_3<_Args1: Copy, _Args2: Copy, T: Copy>(__args: *mut T, __args_2: _Args1, __args_3: _Args2)
where
    T: baseline_compiler::Call<_Args1, _Args2>,
{
    <T as baseline_compiler::Call<_Args1, _Args2>>::call(__args, __args_2, __args_3);
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __invoke_private_name(
    __args: impl Fn(*const PrivateName) -> bool + Copy,
    __args_2: *const PrivateName,
) -> bool {
    __args(__args_2)
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __invoke_class_member_plan_member(
    __args: impl Fn(*const ClassMemberPlanMember) -> bool + Copy,
    __args_2: *const ClassMemberPlanMember,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_closure_5(__args: impl Fn(i8) -> bool + Copy, __args_2: i8) -> bool { __args(__args_2) }

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __invoke_builder_slot_ref<T: Copy>(
    __args: *mut T,
    __args_2: *const pair<BuilderSlot, *mut Statement>,
    __args_3: *mut pair<BuilderSlot, *mut Statement>,
) -> bool
where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
{
    <T as CallWithOps<
        *const pair<BuilderSlot, *mut Statement>,
        *const pair<BuilderSlot, *mut Statement>,
        bool,
        pair<BuilderSlot, *mut Statement>,
        pair<BuilderSlot, *mut Statement>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    >>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "redline")]
#[inline]
pub unsafe fn __invoke_builder_slot<T: Copy>(
    __args: *mut T,
    __args_2: *mut pair<BuilderSlot, *mut Statement>,
    __args_3: *const pair<BuilderSlot, *mut Statement>,
) -> bool
where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
{
    <T as CallWithOps<
        *const pair<BuilderSlot, *mut Statement>,
        *const pair<BuilderSlot, *mut Statement>,
        bool,
        pair<BuilderSlot, *mut Statement>,
        pair<BuilderSlot, *mut Statement>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    >>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_with_2_args_2<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
>(
    __args: *mut T,
    __args_2: U,
) -> V
where
    T: CallWithArgsAndArgs<U, V, W, X, N, M, K>,
{
    <T as CallWithArgsAndArgs<U, V, W, X, N, M, K>>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_move_4<
    _Args0: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: u8,
    const N2_2: u8,
    X: Copy,
>(
    __args: *mut _Args0,
    __args_2: T,
    __args_3: U,
) where
    _Args0: CallWith2Ops_2<T, U, V, W, N, M, K, L, N2, N2_2, X>,
{
    <_Args0 as CallWith2Ops_2<T, U, V, W, N, M, K, L, N2, N2_2, X>>::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_with_3_args_2<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    T2: Copy,
>(
    __args: *mut T,
    __args_2: U,
    __args_3: V,
) -> W
where
    T: CallWithOps<U, V, W, X, Y, Z, N, M, K, L, N2, N2_2, T2>,
{
    <T as CallWithOps<U, V, W, X, Y, Z, N, M, K, L, N2, N2_2, T2>>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_with_2_args_3<T: Copy, U: Copy, V: Copy>(__args: *mut T, __args_2: U)
where
    T: CallWithArgs<U, V>,
{
    <T as CallWithArgs<U, V>>::call(__args, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_ref_move_2<_Args1: Copy, T: Copy, U: Copy, V: Copy>(__args: *mut T, __args_2: _Args1)
where
    T: CallWithRet<U>,
    U: New<_Args1, V>,
{
    <T as CallWithRet<U>>::call(__args, <U as New<_Args1, V>>::new(__args_2));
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
    T: CallWithNativeContext,
{
    <T as CallWithNativeContext>::call(__args, __args_2, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_5<_Args1: Copy, _Args2: Copy, _Args3: Copy, T: Copy>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
) where
    T: js_weak_refs::Call<_Args1, _Args2, _Args3>,
{
    <T as js_weak_refs::Call<_Args1, _Args2, _Args3>>::call(__args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_fn_function<T: Copy>(
    __args: *mut T,
    __args_2: TNode<Name>,
    __args_3: *mut function_2<TNode<Object>>,
) where
    T: CallWithKey,
{
    <T as CallWithKey>::call(__args, __args_2, &mut rt::scoped(function_2::new_move(__args_3)).0);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_js_any_not_smi_ref<T: Copy, U: Copy>(
    __args: *mut T,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<U>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) where
    T: CallWithReceiver<U>,
{
    <T as CallWithReceiver<U>>::call(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_js_any_not_smi_has_property_closure<T: Copy, U: Copy>(
    __args: *mut T,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<U>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) where
    T: CallWithReceiverHeapObject<U>,
{
    <T as CallWithReceiverHeapObject<U>>::call(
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

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_turbofan_compilation_job(
    __args: impl Fn(*mut TurbofanCompilationJob) -> bool + Copy,
    __args_2: *mut TurbofanCompilationJob,
) -> bool {
    __args(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_closure_9(
    __args: impl Fn(UseInterval, LifetimePosition) -> bool + Copy,
    __args_2: UseInterval,
    __args_3: LifetimePosition,
) -> bool {
    __args(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_closure_6(
    __args: impl Fn(*const UsePosition) -> bool + Copy,
    __args_2: *mut UsePosition,
) -> bool {
    __args(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_closure_use_position(
    __args: impl Fn(*const UsePosition, LifetimePosition) -> bool + Copy,
    __args_2: *mut UsePosition,
    __args_3: LifetimePosition,
) -> bool {
    __args(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_use_interval(__args: impl Fn(UseInterval) -> bool + Copy, __args_2: UseInterval) -> bool {
    __args(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_closure_2(__args: impl Fn(MapRef) -> bool + Copy, __args_2: MapRef) -> bool { __args(__args_2) }

#[inline]
pub unsafe fn __invoke_with_2_args<
    T: Copy,
    U: Copy,
    V: Copy,
    const N: i32,
    W: Copy,
    const M: i32,
    const K: usize,
    const L: usize,
>(
    __args: *mut T,
    __args_2: U,
) where
    T: CallWithAlt<U, V, N, W, M, L>,
{
    <T as CallWithAlt<U, V, N, W, M, L>>::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_3<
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
    T2: Copy,
>(
    __args: *mut _Args0,
    __args_2: T,
    __args_3: U,
    __args_4: V,
) -> W
where
    _Args0: CallWith3Args<T, U, V, W, X, Y, Z, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, T2>,
{
    <_Args0 as CallWith3Args<T, U, V, W, X, Y, Z, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, T2>>::call(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_move_6<_Args0: Copy, T: Copy, U: Copy, V: Copy>(ret: *mut T, __args: *mut _Args0, __args_2: U)
where
    _Args0: CallWithAs<T, U, V>,
{
    <_Args0 as CallWithAs<T, U, V>>::call(ret, __args, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_effect_handler(
    __args: impl Fn(*const EffectHandler) -> bool + Copy,
    __args_2: *mut EffectHandler,
) -> bool {
    __args(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_closure_op_index(
    __args: impl Fn(OpIndex, *const Block) -> bool + Copy,
    __args_2: OpIndex,
    __args_3: *mut Block,
) -> bool {
    __args(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_op_index_2(__args: impl Fn(V<Any>) -> bool + Copy, __args_2: OpIndex) -> bool {
    __args(V::<Any>::from_op_index(__args_2))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_op_index(__args: impl Fn(OpIndex) -> bool + Copy, __args_2: OpIndex) -> bool { __args(__args_2) }

#[inline]
pub unsafe fn __invoke_4<_Args1: Copy, _Args2: Copy, _Args3: Copy, T: Copy, U: Copy>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
) -> U
where
    T: CallWithStream<_Args1, _Args2, _Args3, U>,
{
    <T as CallWithStream<_Args1, _Args2, _Args3, U>>::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_f64(__args: impl Fn(f64) -> bool + Copy, __args_2: f64) -> bool { __args(__args_2) }

#[inline]
pub unsafe fn __invoke_f32(__args: impl Fn(f32) -> bool + Copy, __args_2: f32) -> bool { __args(__args_2) }

#[inline]
pub unsafe fn __invoke_closure_4(__args: impl Fn(u8) -> bool + Copy, __args_2: u8) -> bool { __args(__args_2) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_string<T: Copy>(
    __args: *mut T,
    __args_2: VariableMode,
    __args_3: Handle<String>,
    __args_4: Handle<Object>,
) where
    T: CallWithMode,
{
    <T as CallWithMode>::call(
        __args,
        __args_2,
        DirectHandle::from_handle(__args_3),
        DirectHandle::from_handle(__args_4),
    );
}

#[inline]
pub unsafe fn __invoke_with_2_args_4<T: Copy, U: Copy, V: Copy, const N: u16, W: Copy, X: Copy>(
    __args: *mut T,
    __args_2: *mut U,
) -> V
where
    T: CallWithOpts<U, V, N, W, X>,
{
    <T as CallWithOpts<U, V, N, W, X>>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ref_6<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: *mut T,
    __args_2: *const U,
    __args_3: V,
) -> bool
where
    T: CallWithNeedle<U, V, W>,
{
    <T as CallWithNeedle<U, V, W>>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_allocation_observer_counter(
    __args: impl Fn(*const AllocationObserverCounter) -> bool + Copy,
    __args_2: *mut AllocationObserverCounter,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_with_arg_6<T: Copy>(__args: *mut T)
where
    T: Call_5,
{
    <T as Call_5>::call(__args);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_execute_while_parked_closure<T: Copy>(__args: *mut ExecuteWhileParkedClosure<T>)
where
    T: local_heap::Call,
{
    ExecuteWhileParkedClosure::<T>::call_2(__args);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_execute_main_thread_while_parked_closure<T: Copy>(
    __args: *mut ExecuteMainThreadWhileParkedClosure<T>,
) where
    T: local_heap::Call,
{
    ExecuteMainThreadWhileParkedClosure::<T>::call_2(__args);
}

#[inline]
pub unsafe fn __invoke_ref<_Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, T: Copy, U: Copy, const N: i32>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) -> U
where
    T: CallWithSmiValue<_Args1, _Args2, _Args3, _Args4, U, N>,
{
    <T as CallWithSmiValue<_Args1, _Args2, _Args3, _Args4, U, N>>::call(__args, __args_2, __args_3, __args_4, __args_5)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_cached_script(
    __args: impl Fn(*const CachedScript) -> bool + Copy,
    __args_2: *mut CachedScript,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_u16(__args: impl Fn(u16) -> bool + Copy, __args_2: u16) -> bool { __args(__args_2) }

#[inline]
pub unsafe fn __invoke_move_move<_Args0: Copy, _Args1: Copy, _Args2: Copy, T: Copy, const N: u16, U: Copy>(
    __args: *mut _Args0,
    __args_2: *mut _Args1,
    __args_3: *mut _Args2,
) -> T
where
    _Args0: CallWith2Opts<_Args1, _Args2, T, N, U>,
{
    <_Args0 as CallWith2Opts<_Args1, _Args2, T, N, U>>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_deoptimize_reason<_Args1: Copy, T: Copy, const N: u16>(
    __args: *mut HashNodeClosure<T>,
    __args_2: *mut _Args1,
    __args_3: *mut DeoptimizeReason,
) -> usize {
    HashNodeClosure::call_deoptimize_reason::<_, N>(__args, __args_2, __args_3)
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
    _Args0: CallWith3Opts<T>,
{
    <_Args0 as CallWith3Opts<T>>::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_ref_move<_Args1: Copy, T: Copy, U: Copy>(ret: *mut T, __args: *mut U, __args_2: _Args1)
where
    U: CallWithValue<T, _Args1>,
{
    <U as CallWithValue<T, _Args1>>::call(ret, __args, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_cpu_profile(
    __args: impl Fn(unique_ptr<CpuProfile, default_delete<CpuProfile>>) -> bool + Copy,
    __args_2: unique_ptr<CpuProfile, default_delete<CpuProfile>>,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_6<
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
>(
    __args: *mut _Args0,
    __args_2: T,
    __args_3: U,
    __args_4: V,
) where
    _Args0: CallWith3Ops<T, U, V, N, M, K, L, N2, N2_2, N2_3, N2_4>,
{
    <_Args0 as CallWith3Ops<T, U, V, N, M, K, L, N2, N2_2, N2_3, N2_4>>::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_move_3<_Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: *mut _Args0,
    __args_2: T,
    __args_3: U,
    __args_4: V,
    __args_5: W,
) where
    _Args0: CallWith4Args<T, U, V, W>,
{
    <_Args0 as CallWith4Args<T, U, V, W>>::call(__args, __args_2, __args_3, __args_4, __args_5);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand<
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
    __args: *mut ForEachOperandClosure<T>,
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
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand_for_each_operand_closure<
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
    __args: *mut ForEachOperandClosure<T>,
    __args_2: integral_constant<U>,
    __args_3: integral_constant<U>,
    __args_4: integral_constant<U>,
    __args_5: integral_constant<U>,
    __args_6: integral_constant<U>,
    __args_7: integral_constant<U>,
    __args_8: integral_constant<U>,
) where
    ForEachOperandClosure<T>: CallWith7Ops_2<U, integral_constant<U>, N, M, K, L, N2, N2_2, N2_3, N2_4>,
{
    <ForEachOperandClosure<T> as CallWith7Ops_2<U, integral_constant<U>, N, M, K, L, N2, N2_2, N2_3, N2_4>>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_for_each_operand_closure<T: Copy>(
    __args: *mut ForEachOperandClosure<T>,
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
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21,
    );
}

#[inline]
pub unsafe fn __invoke_2<_Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
    _Args0: CallWith12Ops<T, U, V, W, X>,
{
    <_Args0 as CallWith12Ops<T, U, V, W, X>>::call(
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
    W: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
>(
    __args: *mut GetArgumentValuesAsTupleClosure<T>,
    __args_2: integral_constant<U>,
    __args_3: integral_constant<U>,
) -> V
where
    V: iterator::New<u16, W, u16, W>,
{
    GetArgumentValuesAsTupleClosure::call_with_2_ops_bytecode_operand_names_operand::<_, _, W, N, M, K, L>(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_move_5<_Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
    ret: *mut T,
    __args: *mut _Args0,
    __args_2: U,
    __args_3: V,
) where
    _Args0: CallWith2Ops<T, U, V, W, X>,
{
    <_Args0 as CallWith2Ops<T, U, V, W, X>>::call(ret, __args, __args_2, __args_3);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_get_argument_values_as_tuple_closure<T: Copy, U: Copy, const N: u8, const M: i32>(
    __args: *mut GetArgumentValuesAsTupleClosure<T>,
    __args_2: integral_constant<U>,
) -> tuple_1_2<*mut Label> {
    GetArgumentValuesAsTupleClosure::call_with_ops_2::<_, N, M>(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_move<_Args0: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
    __args: *mut _Args0,
    __args_2: T,
    __args_3: U,
    __args_4: U,
    __args_5: V,
) -> W
where
    _Args0: CallWith4Ops<T, U, V, W, X, Y, Z>,
{
    <_Args0 as CallWith4Ops<T, U, V, W, X, Y, Z>>::call(__args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand_2<_Args0: Copy, T: Copy, U: Copy, V: Copy>(
    __args: *mut _Args0,
    __args_2: integral_constant<T>,
    __args_3: integral_constant<T>,
    __args_4: integral_constant<T>,
    __args_5: integral_constant<T>,
    __args_6: integral_constant<T>,
    __args_7: integral_constant<T>,
) -> tuple_6<i16, i16, U, i32, V, V>
where
    _Args0: CallWith6Ops_2<T, U, V, integral_constant<T>>,
{
    <_Args0 as CallWith6Ops_2<T, U, V, integral_constant<T>>>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    )
}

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
) -> tuple_7<i16, i16, u16, U, i32, V, V>
where
    _Args0: CallWith7Ops<T, U, V, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>,
{
    <_Args0 as CallWith7Ops<T, U, V, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    )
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
) -> tuple_12<i16, u32, u32, i32, u32, T, T, T>
where
    _Args0: CallWith12Ops_2<T>,
{
    <_Args0 as CallWith12Ops_2<T>>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_raw_match_closure<T: Copy>(
    __args: *mut RawMatchClosure_27<T>,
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
) -> TupleI32<i16, *const u8, u32> {
    RawMatchClosure_27::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21,
    )
}

#[inline]
pub unsafe fn __invoke_usize_ref<T: Copy>(__args: *mut T, __args_2: usize, __args_3: usize) -> bool
where
    T: CallWithUsize,
{
    rt::ok!(<T as CallWithUsize>::call(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __invoke_with_2_args_6<T: Copy, U: Copy>(__args: *mut T, __args_2: *mut U) -> bool
where
    T: CallWithPrefix<U>,
{
    <T as CallWithPrefix<U>>::call(__args, __args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_value_type(__args: impl Fn(ValueType) -> bool + Copy, __args_2: ValueType) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_closure_u32(
    __args: impl Fn(pair<u32, u32>, pair<u32, u32>) -> bool + Copy,
    __args_2: pair<u32, u32>,
    __args_3: pair<u32, i32>,
) -> bool {
    __args(__args_2, pair::<u32, u32>::from_pair_copy(__args_3))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_catch_case(__args: impl Fn(*const CatchCase) -> bool + Copy, __args_2: *mut CatchCase) -> bool {
    __args(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_tree<T: Copy>(
    __args: *mut StableSortClosure<T>,
    __args_2: *mut *mut Tree,
    __args_3: *const *mut Tree,
) -> bool
where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
        __args, __args_2, __args_3,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_tree_ref<T: Copy>(
    __args: *mut StableSortClosure<T>,
    __args_2: *const *mut Tree,
    __args_3: *mut *mut Tree,
) -> bool
where
    StableSortClosure<T>: CallWithContext<*const *mut Tree, *const *mut Tree, bool>,
{
    <StableSortClosure<T> as CallWithContext<*const *mut Tree, *const *mut Tree, bool>>::call(
        __args, __args_2, __args_3,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ref_move_3<_Args1: Copy, T: Copy>(__args: *mut T, __args_2: *mut _Args1)
where
    _Args1: rt::Destroy + NewWithZone<*mut _Args1, (), false, (), (), false>,
    T: CallWithCompiledWasmModule<_Args1>,
{
    <T as CallWithCompiledWasmModule<_Args1>>::call(
        __args,
        &mut rt::scoped(<_Args1 as NewWithZone<*mut _Args1, (), false, (), (), false>>::new(__args_2)).0,
    );
}

#[inline]
pub unsafe fn __invoke_closure_7(__args: impl Fn(i32) -> bool + Copy, __args_2: i32) -> bool { __args(__args_2) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_memory_range(__args: impl Fn(MemoryRange) -> bool + Copy, __args_2: MemoryRange) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_i8(__args: impl Fn(u8) -> bool + Copy, __args_2: i8) -> bool { __args(__args_2 as u8) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ref_native_module<T: Copy, U: Copy>(__args: *mut T, __args_2: U)
where
    T: CallWithModule,
    shared_ptr<NativeModule>: NewWithZone<U, (), false, (), (), false>,
{
    <T as CallWithModule>::call(
        __args,
        <shared_ptr<NativeModule> as NewWithZone<U, (), false, (), (), false>>::new(__args_2),
    );
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_float32(__args: impl Fn(Float32) -> bool + Copy, __args_2: Float32) -> bool { __args(__args_2) }

#[inline]
pub unsafe fn __invoke_i32<T: Copy>(__args: *mut T, __args_2: i32, __args_3: i32, __args_4: *mut bool) -> u32
where
    T: CallWithLhs,
{
    <T as CallWithLhs>::call(__args, __args_2 as u32, __args_3 as u32, __args_4)
}

#[inline]
pub unsafe fn __invoke_isize<T: Copy>(__args: *mut T, __args_2: isize, __args_3: isize, __args_4: *mut bool) -> usize
where
    T: CallWithLhsUsize,
{
    <T as CallWithLhsUsize>::call(__args, __args_2 as usize, __args_3 as usize, __args_4)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_simd128(__args: impl Fn(Simd128) -> bool + Copy, __args_2: Simd128) -> bool { __args(__args_2) }

#[inline]
pub unsafe fn __invoke_closure(__args: impl Fn() + Copy) { __args(); }

#[inline]
pub unsafe fn __invoke_move_2<
    _Args0: Copy,
    _Args1: Copy,
    _Args2: Copy,
    _Args3: Copy,
    _Args4: Copy,
    T: Copy,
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
    _Args0: CallWith4Inner<T, _Args1, _Args2, _Args3, _Args4, U, V, W, X>,
{
    <_Args0 as CallWith4Inner<T, _Args1, _Args2, _Args3, _Args4, U, V, W, X>>::call(
        ret, __args, __args_2, __args_3, __args_4, __args_5,
    );
}

#[inline]
pub unsafe fn __invoke_7<_Args0: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut T,
    __args: *mut _Args0,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
) where
    _Args0: CallWith3Inner<T, _Args1, _Args2, _Args3, U, V, W>,
{
    <_Args0 as CallWith3Inner<T, _Args1, _Args2, _Args3, U, V, W>>::call(ret, __args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_ref_ref<_Args0: Copy, T: Copy, U: Copy>(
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
    _Args0: CallWith16Inner<T, U>,
{
    <_Args0 as CallWith16Inner<T, U>>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_i32_optional<T: Copy>(
    __args: *mut T,
    __args_2: string_view,
    __args_3: optional<i32>,
    __args_4: *mut FuzzTestFuzzerImplInput,
) where
    T: CallWithStringView,
{
    <T as CallWithStringView>::call(
        __args,
        __args_2,
        __args_3,
        &mut rt::scoped(FuzzTestFuzzerImplInput::new_move(__args_4)).0,
    );
}

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn __invoke_run_closure(
    __args: *mut TestSuiteRunClosure,
    __args_2: *mut TestInfo,
    __args_3: *mut TestInfo,
) -> bool {
    TestSuiteRunClosure::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_elements_kind(__args: impl Fn(ElementsKind) -> bool + Copy, __args_2: ElementsKind) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_find_generic_closure_ptr<T: Copy, U: Copy>(
    __args: *mut FindGenericClosure<*mut *mut T, *mut U>,
    __args_2: *mut T,
) -> bool {
    FindGenericClosure::call_ptr(__args, __args_2)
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

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_destroy_closure_2<T: Copy>(
    __args: *mut DestroyClosure<__traits<Ok<T>, Err<TemporalError>>>,
    __args_2: *mut __alt<0, Ok<T>>,
) where
    T: Dtor<(), (), (), 0, 0, 0>,
{
    DestroyClosure::<__traits<Ok<T>, Err<TemporalError>>>::call_alt(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_destroy_closure<T: Copy, const N: usize, U: Copy>(
    __args: *mut DestroyClosure<
        __traits_4<
            ElementOfImplCorpusType,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
    >,
    __args_2: *mut __alt<N, list<U, allocator<U>>>,
) {
    DestroyClosure::<
        __traits_4<
            ElementOfImplCorpusType,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
    >::call_alt(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_destroy_closure_3<T: Copy, const N: usize, U: Copy>(
    __args: *mut DestroyClosure<T>,
    __args_2: *mut __alt<N, vector<U, allocator<U>>>,
) where
    U: Dtor<(), (), (), 0, 0, 0>,
{
    DestroyClosure::call_alt_2(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_generic_construct_closure_2<T: Copy, U: Copy, V: Copy>(
    __args: *mut GenericConstructClosure<T, *const __copy_constructor<T, U>, U>,
    __args_2: *const __alt<1, V>,
) where
    U: NewWithInPlaceIndexTAndArgs<1, *const V, *const V>,
{
    GenericConstructClosure::<T, *const __copy_constructor<T, U>, U>::call_alt_6::<V>(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_generic_construct_closure<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: *mut GenericConstructClosure<
        T,
        *const __copy_constructor<T, UnionAvailable<U, 0, V>>,
        UnionAvailable<U, 0, V>,
    >,
    __args_2: *const __alt<2, W>,
) where
    U: ConstructWithInPlaceIndexT<1, *const W, *const W>,
{
    GenericConstructClosure::<T, *const __copy_constructor<T, UnionAvailable<U, 0, V>>, UnionAvailable<U, 0, V>>::call_alt_5::<W>(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_generic_construct_closure_move<T: Copy, U: Copy, V: Copy>(
    __args: *mut GenericConstructClosure<T, __move_constructor<T, U>, U>,
    __args_2: *mut __alt<1, V>,
) where
    U: NewWithInPlaceIndexTAndArgs<1, *mut V, V>,
{
    GenericConstructClosure::<T, __move_constructor<T, U>, U>::call_alt_move_5::<V>(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_generic_construct_closure_move_2<T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: *mut GenericConstructClosure<T, __move_constructor<T, UnionAvailable<U, 0, V>>, UnionAvailable<U, 0, V>>,
    __args_2: *mut __alt<2, W>,
) where
    U: ConstructWithInPlaceIndexT<1, *mut W, W>,
{
    GenericConstructClosure::<T, __move_constructor<T, UnionAvailable<U, 0, V>>, UnionAvailable<U, 0, V>>::call_alt_move_6::<W>(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_prog(__args: impl Fn(*mut Prog) + Copy, __args_2: *mut Prog) { __args(__args_2); }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_re2(__args: impl Fn(*const RE2) + Copy, __args_2: *const RE2) { __args(__args_2); }

#[inline]
pub unsafe fn __invoke_with_3_args_3<T: Copy, U: Copy, V: Copy>(
    __args: Option<unsafe fn(T, U) -> V>,
    __args_2: T,
    __args_3: U,
) -> V {
    rt::known(__args)(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref_2<T: Copy>(__args: Option<unsafe fn(T) -> bool>, __args_2: T) -> bool {
    rt::known(__args)(__args_2)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_with_arg_3<_Args0: Copy, T: Copy, U: Copy>(__args: _Args0) -> T
where
    U: backing_store::Call<_Args0, T>,
{
    <U as backing_store::Call<_Args0, T>>::call(__args)
}

#[inline]
pub unsafe fn __invoke_9<_Args1: Copy, _Args2: Copy, T: Copy>(__args: *const T, __args_2: _Args1, __args_3: _Args2)
where
    T: CallWithIndex<_Args1, _Args2>,
{
    <T as CallWithIndex<_Args1, _Args2>>::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_with_2_args_5<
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
    V: CallWithTest<_Args0, T, U, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>,
{
    <V as CallWithTest<_Args0, T, U, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>>::call(__args, __args_2)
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
    U: CallWithTarget<T>,
{
    <U as CallWithTarget<T>>::call(ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[inline]
pub unsafe fn __invoke_with_3_args_4<_Args0: Copy, T: Copy, U: Copy, V: Copy>(
    __args: _Args0,
    __args_2: T,
    __args_3: T,
) -> U
where
    V: CallWithMin<_Args0, T, U>,
{
    <V as CallWithMin<_Args0, T, U>>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_with_4_args<T: Copy, U: Copy, V: Copy, W: Copy>(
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
    *mut rt::MemberFn: InvokeMember<T, *const U>,
{
    <__perfect_forward_impl<*const CanonicalEquality>>::call_with_2_args::<_, U>(
        __args as *mut __perfect_forward_impl<*const CanonicalEquality>,
        __args_2,
        __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_with_3_args<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
    __args: T,
    __args_2: U,
    __args_3: V,
) -> W
where
    T: algorithm::CallWithLhs<U, V, W, X, Y>,
{
    <T as algorithm::CallWithLhs<U, V, W, X, Y>>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke<_Args1: Copy, T: Copy, U: Copy, V: Copy>(__args: T, __args_2: U) -> V
where
    T: CallWithI8<U, V, _Args1>,
{
    <T as CallWithI8<U, V, _Args1>>::call(__args, __args_2)
}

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
pub unsafe fn __invoke_with_arg_4<T: Copy>(__args: Option<unsafe fn() -> T>) -> T { rt::known(__args)() }

#[inline]
pub unsafe fn __invoke_with_3_args_5<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
pub unsafe fn __invoke_ref_8<T: Copy, U: Copy, V: Copy>(__args: T, __args_2: U) -> V
where
    T: CallWithArgsAndArgsIsolate<U, V>,
{
    <T as CallWithArgsAndArgsIsolate<U, V>>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ref_4<_Args1: Copy, _Args2: Copy, T: Copy, U: Copy>(
    __args: T,
    __args_2: _Args1,
    __args_3: _Args2,
) -> U
where
    T: CallWith2Args<_Args1, _Args2, U>,
{
    <T as CallWith2Args<_Args1, _Args2, U>>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_impl<_Args2: Copy, T: Copy, U: Copy>(
    __args: *mut ActionIgnoreArgs<ReturnActionImpl<T, U>>,
    __args_2: *mut *mut Isolate,
    __args_3: *mut _Args2,
) -> U {
    ActionIgnoreArgs::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_with_arg_7<T: Copy>(__args: T) -> usize
where
    T: Call_4<usize>,
{
    <T as Call_4<usize>>::call(__args)
}

#[inline]
pub unsafe fn __invoke_with_arg_8<T: Copy>(__args: T)
where
    T: Call_6,
{
    <T as Call_6>::call(__args);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_ref_5<T: Copy>(__args: T, __args_2: *mut LiveRange, __args_3: *mut LiveRange) -> bool
where
    T: algorithm::CallWithValue<LiveRange>,
{
    <T as algorithm::CallWithValue<LiveRange>>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_u8_ref<T: Copy>(
    __args: *mut FirstLessThan<T>,
    __args_2: *const pair<span<u8, *const u8>, T>,
    __args_3: *mut pair<span<u8, *const u8>, T>,
) -> bool {
    FirstLessThan::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_u8<T: Copy>(
    __args: *mut FirstLessThan<T>,
    __args_2: *mut pair<span<u8, *const u8>, T>,
    __args_3: *const pair<span<u8, *const u8>, T>,
) -> bool {
    FirstLessThan::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref<T: Copy>(__args: Option<unsafe fn(*mut T)>, __args_2: *mut T) {
    rt::known(__args)(__args_2);
}

#[inline]
pub unsafe fn __invoke_8<_Args2: Copy, _Args3: Copy, _Args4: Copy, T: Copy>(
    __args: Option<unsafe fn(*mut T, _Args2, _Args3, _Args4)>,
    __args_2: *mut T,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) {
    rt::known(__args)(__args_2, __args_3, __args_4, __args_5);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_register_register<_Args2: Copy, _Args5: Copy, T: Copy, U: Copy, V: Copy>(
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
#[inline]
pub unsafe fn __invoke_register<_Args2: Copy, _Args4: Copy, _Args5: Copy, T: Copy, U: Copy>(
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
#[inline]
pub unsafe fn __invoke_fn<_Args2: Copy, _Args3: Copy, _Args4: Copy, T: Copy, U: Copy, V: Copy>(
    __args: Option<unsafe fn(*mut MaglevAssembler, T, U, V)>,
    __args_2: *mut MaglevAssembler,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), rt::same_bytes(__args_5));
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_ptr_2<T: Copy>(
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
pub unsafe fn __invoke_zone_label_ref_ptr<_Args6: Copy, T: Copy, U: Copy>(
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

impl<U: Copy, V: Copy, T: Copy, W: Copy, const N: usize, const M: i32> functional::Invoke<U, V, *mut T, W, N, M>
    for *mut T
where
    T: CallWithSeed<U, V, N, M>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: U) -> V { __invoke_ref_7::<T, U, V, N, M>(__args, __args_2) }
}

#[cfg(feature = "redline")]
rt::forward!(*const i8 as algorithm::Invoke<*const i8, *const *const i8>: __invoke(__args: impl Fn(*const i8) -> bool + Copy, __args_2: Self) -> bool = __invoke_str);
#[cfg(feature = "redline")]
rt::forward!(UngeneratedKind as algorithm::Invoke<UngeneratedKind, *const UngeneratedKind>: __invoke(__args: impl Fn(UngeneratedKind) -> bool + Copy, __args_2: Self) -> bool = __invoke_ungenerated_kind);

impl<U: Copy, T: Copy, T_2: Copy, const N: u16> Invoke<U, T, N> for *mut T_2
where
    T_2: Call<U, N>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> U { __invoke_with_arg::<T_2, U, N>(__args) }
}

#[cfg(feature = "redline")]
impl InvokeString<*const PrivateName> for *mut PrivateName {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(*const PrivateName) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_private_name_ref(__args, __args_2)
    }
}

#[cfg(feature = "redline")]
rt::forward!(*mut BuiltinFunction as InvokeString<*const BuiltinFunction>: __invoke(__args: impl Fn(*const BuiltinFunction) -> bool + Copy, __args_2: Self) -> bool = __invoke_builtin_function);

impl<T: Copy> algorithm::Invoke<usize, T> for usize {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(usize) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_closure_8(__args, __args_2)
    }
}

#[cfg(feature = "redline")]
rt::forward!(*const ParamSpec as InvokeString<*const ParamSpec>: __invoke(__args: impl Fn(*const ParamSpec) -> bool + Copy, __args_2: Self) -> bool = __invoke_param_spec);

impl InvokeString<*const string> for *const string {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(*const string) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_string_2(__args, __args_2)
    }
}

impl InvokeString<*const string> for *mut string {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(*const string) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_string_ref(__args, __args_2)
    }
}

impl<T: Copy> algorithm::Invoke<u32, T> for u32 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(u32) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_closure_3(__args, __args_2)
    }
}

#[cfg(feature = "redline")]
rt::forward!(*mut Binding as algorithm::Invoke<*mut Binding, *mut *mut Binding>: __invoke(__args: impl Fn(*mut Binding) -> bool + Copy, __args_2: Self) -> bool = __invoke_binding);

impl<_Args1: Copy, _Args2: Copy, T: Copy> InvokeDumpClosure<_Args1, _Args2> for *mut T
where
    T: baseline_compiler::Call<_Args1, _Args2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2) {
        __invoke_ref_3::<_Args1, _Args2, T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "redline")]
rt::forward!(*mut Variable as InvokeString<*const Variable>: __invoke(__args: impl Fn(*const Variable) -> bool + Copy, __args_2: Self) -> bool = __invoke_variable);

#[cfg(feature = "redline")]
impl InvokeString<*const PrivateName> for *const PrivateName {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(*const PrivateName) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_private_name(__args, __args_2)
    }
}

#[cfg(feature = "redline")]
impl InvokeString<*const ClassMemberPlanMember> for *const ClassMemberPlanMember {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(*const ClassMemberPlanMember) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_class_member_plan_member(__args, __args_2)
    }
}

impl<T: Copy> algorithm::Invoke<i8, T> for i8 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(i8) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_closure_5(__args, __args_2)
    }
}

#[cfg(feature = "redline")]
rt::forward!(*mut KnownKey as InvokeString<*const KnownKey>: __invoke(__args: impl Fn(*const KnownKey) -> bool + Copy, __args_2: Self) -> bool = __invoke_known_key);
#[cfg(feature = "redline")]
rt::forward!(*mut Statement as algorithm::Invoke<*mut Statement, *mut *mut Statement>: __invoke(__args: impl Fn(*mut Statement) -> bool + Copy, __args_2: Self) -> bool = __invoke_statement);

#[cfg(feature = "redline")]
impl<T: Copy>
    InvokeMutateClosure<
        BuilderSlot,
        *mut Statement,
        *const pair<BuilderSlot, *mut Statement>,
        *mut pair<BuilderSlot, *mut Statement>,
    > for *mut T
where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *const pair<BuilderSlot, *mut Statement>,
        __args_3: *mut pair<BuilderSlot, *mut Statement>,
    ) -> bool {
        __invoke_builder_slot_ref::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "redline")]
impl<T: Copy>
    InvokeMutateClosureMut<
        *mut pair<BuilderSlot, *mut Statement>,
        *const pair<BuilderSlot, *mut Statement>,
        *mut pair<BuilderSlot, *mut Statement>,
        *const pair<BuilderSlot, *mut Statement>,
        (),
    > for *mut T
where
    T: CallWithOps<
            *const pair<BuilderSlot, *mut Statement>,
            *const pair<BuilderSlot, *mut Statement>,
            bool,
            pair<BuilderSlot, *mut Statement>,
            pair<BuilderSlot, *mut Statement>,
            (),
            0,
            0,
            0,
            0,
            0,
            0,
            (),
        >,
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut pair<BuilderSlot, *mut Statement>,
        __args_3: *const pair<BuilderSlot, *mut Statement>,
    ) -> bool {
        __invoke_builder_slot::<T>(__args, __args_2, __args_3)
    }
}

impl<U: Copy, T: Copy, V: Copy, T_2: Copy, V_2: Copy> InvokeCloneElementsOfFixedArrayClosure<U, T, V, V_2> for *mut T_2
where
    T_2: CallWithArgs<U, V_2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: U) { __invoke_with_2_args_3::<T_2, U, V_2>(__args, __args_2) }
}

#[cfg(feature = "builtins")]
impl<T: Copy> InvokeFn<TNode<NativeContext>, TNode<JSPromise>, TNode<JSReceiver>, *mut CodeAssemblerLabel, *mut T>
    for *mut T
where
    T: CallWithNativeContext,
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
rt::forward!(RpoNumber as algorithm::Invoke<RpoNumber, *mut RpoNumber>: __invoke(__args: impl Fn(RpoNumber) -> bool + Copy, __args_2: Self) -> bool = __invoke_rpo_number);

#[cfg(feature = "v8")]
impl<T: Copy> InvokeUseInterval<UseInterval, LifetimePosition, T, *const LifetimePosition> for UseInterval {
    #[inline(always)]
    unsafe fn __invoke(
        __args: impl Fn(UseInterval, LifetimePosition) -> bool + Copy,
        __args_2: Self,
        __args_3: LifetimePosition,
    ) -> bool {
        __invoke_closure_9(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut UsePosition as InvokeUseInterval<*mut UsePosition, LifetimePosition, *const *mut UsePosition, *const LifetimePosition>: __invoke(__args: impl Fn(*mut UsePosition, LifetimePosition) -> bool + Copy, __args_2: Self, __args_3: LifetimePosition) -> bool = __invoke_use_position);

#[cfg(feature = "v8")]
impl<T: Copy> algorithm::Invoke<*const UsePosition, T> for *mut UsePosition {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(*const UsePosition) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_closure_6(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl InvokeUseInterval<*const UsePosition, LifetimePosition, *mut *mut UsePosition, *const LifetimePosition>
    for *mut UsePosition
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: impl Fn(*const UsePosition, LifetimePosition) -> bool + Copy,
        __args_2: Self,
        __args_3: LifetimePosition,
    ) -> bool {
        __invoke_closure_use_position(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut SpillRange as algorithm::Invoke<*const SpillRange, *mut *mut SpillRange>: __invoke(__args: impl Fn(*const SpillRange) -> bool + Copy, __args_2: Self) -> bool = __invoke_spill_range);

#[cfg(feature = "v8")]
impl algorithm::Invoke<UseInterval, *mut UseInterval> for UseInterval {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(UseInterval) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_use_interval(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut LiveRange as InvokeUseInterval<*const LiveRange, LifetimePosition, *mut *mut LiveRange, *const LifetimePosition>: __invoke(__args: impl Fn(*const LiveRange, LifetimePosition) -> bool + Copy, __args_2: Self, __args_3: LifetimePosition) -> bool = __invoke_live_range);

#[cfg(feature = "v8")]
impl<T: Copy> algorithm::Invoke<MapRef, T> for MapRef {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(MapRef) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_closure_2(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl InvokeEffectHandler<EffectHandler> for *mut EffectHandler {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(*const EffectHandler) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_effect_handler(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl InvokeOpIndex<*const Block, *mut Block, *const OpIndex, *const *mut Block> for OpIndex {
    #[inline(always)]
    unsafe fn __invoke(
        __args: impl Fn(OpIndex, *const Block) -> bool + Copy,
        __args_2: Self,
        __args_3: *mut Block,
    ) -> bool {
        __invoke_closure_op_index(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl algorithm::Invoke<V<Any>, *const OpIndex> for OpIndex {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(V<Any>) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_op_index_2(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl algorithm::Invoke<OpIndex, *const OpIndex> for OpIndex {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(OpIndex) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_op_index(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(SwitchOpCase as algorithm::Invoke<SwitchOpCase, *mut SwitchOpCase>: __invoke(__args: impl Fn(SwitchOpCase) -> bool + Copy, __args_2: Self) -> bool = __invoke_switch_op_case_closure);

impl algorithm::Invoke<f64, *mut f64> for f64 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(f64) -> bool + Copy, __args_2: Self) -> bool { __invoke_f64(__args, __args_2) }
}

impl algorithm::Invoke<f32, *mut f32> for f32 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(f32) -> bool + Copy, __args_2: Self) -> bool { __invoke_f32(__args, __args_2) }
}

impl<T: Copy> algorithm::Invoke<u8, T> for u8 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(u8) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_closure_4(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(MemoryRange as InvokeOpIndex<MemoryRange, MemoryRange, *const MemoryRange, *const MemoryRange>: __invoke(__args: impl Fn(MemoryRange, MemoryRange) -> bool + Copy, __args_2: Self, __args_3: Self) -> bool = type_traits::__invoke_memory_range);

impl<U: Copy, V: Copy, T: Copy, W: Copy, T_2: Copy, W_2: Copy>
    InvokeMutateClosureMut<*const U, V, *const T, *const W, W_2> for *mut T_2
where
    T_2: CallWithNeedle<U, V, W_2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const U, __args_3: V) -> bool {
        __invoke_ref_6::<T_2, U, V, W_2>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl InvokeString<*const AllocationObserverCounter> for *mut AllocationObserverCounter {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(*const AllocationObserverCounter) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_allocation_observer_counter(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*mut SweepingState as InvokeString<*const SweepingState>: __invoke(__args: impl Fn(*const SweepingState) -> bool + Copy, __args_2: Self) -> bool = __invoke_sweeping_state);
#[cfg(feature = "v8")]
rt::forward!(*mut BasePage as InvokeBasePage<*const BasePage, *mut *mut BasePage>: __invoke(__args: impl Fn(*const BasePage) -> bool + Copy, __args_2: Self) -> bool = __invoke_base_page);
#[cfg(feature = "v8")]
rt::forward!(*mut GCCallbacksInSafepointCallbackData as InvokeString<*mut GCCallbacksInSafepointCallbackData>: __invoke(__args: impl Fn(*mut GCCallbacksInSafepointCallbackData) -> bool + Copy, __args_2: Self) -> bool = __invoke_callback_data);
#[cfg(feature = "v8")]
rt::forward!(*mut GCCallbacksCallbackData as InvokeString<*mut GCCallbacksCallbackData>: __invoke(__args: impl Fn(*mut GCCallbacksCallbackData) -> bool + Copy, __args_2: Self) -> bool = __invoke_callback_data_2);
#[cfg(feature = "v8")]
rt::forward!(*mut PooledVirtualMemory as InvokeString<*mut PooledVirtualMemory>: __invoke(__args: impl Fn(*mut PooledVirtualMemory) -> bool + Copy, __args_2: Self) -> bool = __invoke_pooled_virtual_memory);
#[cfg(feature = "v8")]
rt::forward!(*mut PooledPage as InvokeString<*mut PooledPage>: __invoke(__args: impl Fn(*mut PooledPage) -> bool + Copy, __args_2: Self) -> bool = __invoke_pooled_page);
#[cfg(feature = "v8")]
rt::forward!(*mut LargePage as InvokeBasePage<*mut LargePage, *mut *mut LargePage>: __invoke(__args: impl Fn(*mut LargePage) -> bool + Copy, __args_2: Self) -> bool = __invoke_large_page);

#[cfg(feature = "v8")]
impl InvokeCachedScript<CachedScript> for *mut CachedScript {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(*const CachedScript) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_cached_script(__args, __args_2)
    }
}

impl algorithm::Invoke<u16, *const u16> for u16 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(u16) -> bool + Copy, __args_2: Self) -> bool { __invoke_u16(__args, __args_2) }
}

#[cfg(feature = "v8")]
rt::forward!(*mut MaglevLoopPeelInfo as InvokeEffectHandler<MaglevLoopPeelInfo>: __invoke(__args: impl Fn(*const MaglevLoopPeelInfo) -> bool + Copy, __args_2: Self) -> bool = __invoke_maglev_loop_peel_info);
#[cfg(feature = "v8")]
rt::forward!(*mut ValueNode as algorithm::Invoke<*mut ValueNode, *mut *mut ValueNode>: __invoke(__args: impl Fn(*mut ValueNode) -> bool + Copy, __args_2: Self) -> bool = type_traits::__invoke_value_node);
#[cfg(feature = "v8")]
rt::forward!(unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>> as algorithm::Invoke<unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>, *mut unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>>: __invoke(__args: impl Fn(unique_ptr<HeapSnapshot, default_delete<HeapSnapshot>>) -> bool + Copy, __args_2: Self) -> bool = __invoke_heap_snapshot);

#[cfg(feature = "v8")]
impl
    algorithm::Invoke<
        unique_ptr<CpuProfile, default_delete<CpuProfile>>,
        *mut unique_ptr<CpuProfile, default_delete<CpuProfile>>,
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
rt::forward!(*mut CpuProfileSampleInfo as InvokeCachedScript<CpuProfileSampleInfo>: __invoke(__args: impl Fn(*const CpuProfileSampleInfo) -> bool + Copy, __args_2: Self) -> bool = __invoke_sample_info);

impl<T: Copy, U: Copy, V: Copy, W: Copy, _Args0: Copy, X: Copy, Y: Copy, Z: Copy, X_2: Copy, Y_2: Copy, Z_2: Copy>
    InvokeGetArgumentValuesAsTupleClosure<T, U, U, V, W, _Args0, X, Y, Y, Z, X_2, Y_2, Z_2> for *mut _Args0
where
    _Args0: CallWith4Ops<T, U, V, W, X_2, Y_2, Z_2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U, __args_4: U, __args_5: V) -> W {
        __invoke_move::<_Args0, T, U, V, W, X_2, Y_2, Z_2>(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[cfg(feature = "v8")]
rt::forward!(u32 as InvokeOpIndex<BuiltinLookupEntry, BuiltinLookupEntry, *const u32, *const BuiltinLookupEntry>: __invoke(__args: impl Fn(u32, BuiltinLookupEntry) -> bool + Copy, __args_2: Self, __args_3: BuiltinLookupEntry) -> bool = __invoke_u32_builtin_lookup_entry);
#[cfg(feature = "v8")]
rt::forward!(*mut Cluster as algorithm::Invoke<*const Cluster, *mut *mut Cluster>: __invoke(__args: impl Fn(*const Cluster) -> bool + Copy, __args_2: Self) -> bool = __invoke_cluster);

#[cfg(feature = "v8")]
impl algorithm::Invoke<ValueType, *const ValueType> for ValueType {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(ValueType) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_value_type(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
impl InvokeEffectHandler<CatchCase> for *mut CatchCase {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(*const CatchCase) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_catch_case(__args, __args_2)
    }
}

#[cfg(feature = "v8")]
rt::forward!(*const EntryValue as InvokeEntryValue<i32, *const i32>: __invoke(__args: impl Fn(*const EntryValue, i32) -> bool + Copy, __args_2: Self, __args_3: i32) -> bool = __invoke_entry_value);
#[cfg(feature = "v8")]
rt::forward!(*mut WeakScriptHandle as InvokeString<*const WeakScriptHandle>: __invoke(__args: impl Fn(*const WeakScriptHandle) -> bool + Copy, __args_2: Self) -> bool = __invoke_weak_script_handle);
#[cfg(feature = "v8")]
rt::forward!(*const WasmMemory as InvokeString<*const WasmMemory>: __invoke(__args: impl Fn(*const WasmMemory) -> bool + Copy, __args_2: Self) -> bool = __invoke_wasm_memory);
#[cfg(feature = "v8")]
rt::forward!(u32 as InvokeUseInterval<u32, usize, *const u32, *const usize>: __invoke(__args: impl Fn(u32, usize) -> bool + Copy, __args_2: Self, __args_3: usize) -> bool = __invoke_u32_usize);

impl<T: Copy> algorithm::Invoke<i32, T> for i32 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(i32) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_closure_7(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl algorithm::Invoke<MemoryRange, *mut MemoryRange> for MemoryRange {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(MemoryRange) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_memory_range(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(pair<LocationOperand, LocationOperand> as algorithm::Invoke<pair<LocationOperand, LocationOperand>, *mut pair<LocationOperand, LocationOperand>>: __invoke(__args: impl Fn(pair<LocationOperand, LocationOperand>) -> bool + Copy, __args_2: Self) -> bool = __invoke_location_operand);
#[cfg(feature = "unittests")]
rt::forward!(*const AllocatedOperand as InvokeString<*const AllocatedOperand>: __invoke(__args: impl Fn(*const AllocatedOperand) -> bool + Copy, __args_2: Self) -> bool = __invoke_allocated_operand);

impl algorithm::Invoke<u8, *mut i8> for i8 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(u8) -> bool + Copy, __args_2: Self) -> bool { __invoke_i8(__args, __args_2) }
}

#[cfg(feature = "unittests")]
impl algorithm::Invoke<Float32, *const Float32> for Float32 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(Float32) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_float32(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
impl algorithm::Invoke<Simd128, *const Simd128> for Simd128 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(Simd128) -> bool + Copy, __args_2: Self) -> bool {
        __invoke_simd128(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut WasmCode as algorithm::Invoke<*const WasmCode, *mut *mut WasmCode>: __invoke(__args: impl Fn(*const WasmCode) -> bool + Copy, __args_2: Self) -> bool = __invoke_wasm_code);
#[cfg(feature = "benchmarks")]
rt::forward!(*const BenchmarkReporterRun as InvokeString<*const BenchmarkReporterRun>: __invoke(__args: impl Fn(*const BenchmarkReporterRun) -> bool + Copy, __args_2: Self) -> bool = __invoke_benchmark_reporter_run);
#[cfg(feature = "v8")]
rt::forward!(*const PairU8SpanU8 as InvokeEntryValue<span<u8, *const u8>, *const span<u8, *const u8>>: __invoke(__args: impl Fn(*const PairU8SpanU8, span<u8, *const u8>) -> bool + Copy, __args_2: Self, __args_3: span<u8, *const u8>) -> bool = type_traits::__invoke_u8);
#[cfg(feature = "v8")]
rt::forward!(*const pair<span<u8, *const u8>, rt::MemberFn> as InvokeEntryValue<span<u8, *const u8>, *const span<u8, *const u8>>: __invoke(__args: impl Fn(*const pair<span<u8, *const u8>, rt::MemberFn>, span<u8, *const u8>) -> bool + Copy, __args_2: Self, __args_3: span<u8, *const u8>) -> bool = __invoke_u8_2);
#[cfg(feature = "unittests")]
rt::forward!(*const PairU8SpanTestObject as InvokeEntryValue<span<u8, *const u8>, *const span<u8, *const u8>>: __invoke(__args: impl Fn(*const PairU8SpanTestObject, span<u8, *const u8>) -> bool + Copy, __args_2: Self, __args_3: span<u8, *const u8>) -> bool = crate::test_::unittests::copies::lib::type_traits::__invoke_closure);
#[cfg(feature = "v8")]
rt::forward!(*const PairU8SpanDomainDispatcher as InvokeEntryValue<span<u8, *const u8>, *const span<u8, *const u8>>: __invoke(__args: impl Fn(*const PairU8SpanDomainDispatcher, span<u8, *const u8>) -> bool + Copy, __args_2: Self, __args_3: span<u8, *const u8>) -> bool = __invoke_u8_8);
#[cfg(feature = "v8")]
rt::forward!(bool as algorithm::Invoke<bool, *const bool>: __invoke(__args: impl Fn(bool) -> bool + Copy, __args_2: Self) -> Self = __invoke_bool);
#[cfg(feature = "v8")]
rt::forward!(*mut FreeListEntry as algorithm::Invoke<*mut FreeListEntry, *const *mut FreeListEntry>: __invoke(__args: impl Fn(*mut FreeListEntry) -> bool + Copy, __args_2: Self) -> bool = __invoke_free_list_entry);
#[cfg(feature = "unittests")]
rt::forward!(*mut Regexp as algorithm::Invoke<*mut Regexp, *mut *mut Regexp>: __invoke(__args: impl Fn(*mut Regexp) -> bool + Copy, __args_2: Self) -> bool = __invoke_regexp);
#[cfg(feature = "unittests")]
rt::forward!(*mut WasmCode as algorithm::Invoke<*mut WasmCode, *mut *mut WasmCode>: __invoke(__args: impl Fn(*mut WasmCode) -> bool + Copy, __args_2: Self) -> bool = __invoke_wasm_code_2);
#[cfg(feature = "tests")]
rt::forward!(*mut SubstituteArgIdClosure as functional::Invoke<*mut rt::f80, u32, SubstituteArgIdClosure, *mut rt::f80, 0, 0>: __invoke(__args: Self, __args_2: *mut rt::f80) -> u32 = __invoke_rtf80_substitute_arg_id_closure);

#[cfg(feature = "unittests")]
impl InvokeClosure for *mut Prog {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(*mut Prog) + Copy, __args_2: Self) { __invoke_prog(__args, __args_2) }
}

#[cfg(feature = "unittests")]
rt::forward!(pair<i32, i32> as algorithm::Invoke<pair<i32, i32>, *mut pair<i32, i32>>: __invoke(__args: impl Fn(pair<i32, i32>) -> bool + Copy, __args_2: Self) -> bool = __invoke_i32_pair);

#[cfg(feature = "unittests")]
impl InvokeClosure for *const RE2 {
    #[inline(always)]
    unsafe fn __invoke(__args: impl Fn(*const RE2) + Copy, __args_2: Self) { __invoke_re2(__args, __args_2) }
}

impl<T: Copy, U: Copy> functional::Invoke<T, bool, *mut Option<unsafe fn(T) -> bool>, U, 0, 0>
    for Option<unsafe fn(T) -> bool>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T) -> bool { __invoke_fn_ref_2::<T>(__args, __args_2) }
}

#[cfg(feature = "v8")]
rt::forward!(*mut rt::MemberFn as InvokeMember<*const CanonicalType, *const CanonicalType>: __invoke(__args: Self, __args_2: *const CanonicalEquality, __args_3: *const CanonicalType, __args_4: *const CanonicalType) -> bool = __invoke_member_canonical_type);
#[cfg(feature = "v8")]
rt::forward!(*mut rt::MemberFn as InvokeMember<CanonicalValueType, *const CanonicalValueType>: __invoke(__args: Self, __args_2: *const CanonicalEquality, __args_3: CanonicalValueType, __args_4: CanonicalValueType) -> bool = __invoke_member_canonical_value_type);

impl<_Args1: Copy, _Args2: Copy, T: Copy> InvokeDumpClosure<_Args1, _Args2> for *const T
where
    T: CallWithIndex<_Args1, _Args2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2) {
        __invoke_9::<_Args1, _Args2, T>(__args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy> Invoke<T, U, 0> for Option<unsafe fn() -> T> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> T { __invoke_with_arg_4::<T>(__args) }
}

impl<const M: usize, const K: usize, T: Copy, const N: usize>
    InvokeGetArgumentValuesAsTupleClosure<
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

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeMutateClosure<span<u8, *const u8>, T, *const pair<span<u8, *const u8>, T>, *mut pair<span<u8, *const u8>, T>>
    for *mut FirstLessThan<T>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *const pair<span<u8, *const u8>, T>,
        __args_3: *mut pair<span<u8, *const u8>, T>,
    ) -> bool {
        __invoke_u8_ref::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeMutateClosureMut<
        *mut pair<span<u8, *const u8>, T>,
        *const pair<span<u8, *const u8>, T>,
        *mut pair<span<u8, *const u8>, T>,
        *const pair<span<u8, *const u8>, T>,
        (),
    > for *mut FirstLessThan<T>
{
    #[inline(always)]
    unsafe fn __invoke(
        __args: Self,
        __args_2: *mut pair<span<u8, *const u8>, T>,
        __args_3: *const pair<span<u8, *const u8>, T>,
    ) -> bool {
        __invoke_u8::<T>(__args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy> InvokeCloneElementsOfFixedArrayClosure<*mut T, *mut Option<unsafe fn(*mut T)>, U, ()>
    for Option<unsafe fn(*mut T)>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut T) { __invoke_fn_ref::<T>(__args, __args_2) }
}

impl<T: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, U: Copy> InvokeFn<*mut T, _Args2, _Args3, _Args4, U>
    for Option<unsafe fn(*mut T, _Args2, _Args3, _Args4)>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut T, __args_3: _Args2, __args_4: _Args3, __args_5: _Args4) {
        __invoke_8::<_Args2, _Args3, _Args4, T>(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)> as Invoke2Registers<ObjectConversion, Register, Register, *mut ToNumberOrNumeric, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ObjectConversion, __args_4: Register, __args_5: Register, __args_6: *mut ToNumberOrNumeric, __args_7: ZoneLabelRef) = __invoke_fn_object_conversion);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize)> as Invoke3Registers<Register, Register, *mut StoreContextSlotWithWriteBarrier, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: Register, __args_4: Register, __args_5: Register, __args_6: Register, __args_7: *mut StoreContextSlotWithWriteBarrier, __args_8: ZoneLabelRef, __args_9: ZoneLabelRef) = __invoke_fn_fn_register);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)> as Invoke2Registers<Register, Register, Register, RegisterSnapshot, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: Register, __args_4: Register, __args_5: Register, __args_6: RegisterSnapshot, __args_7: ZoneLabelRef) = __invoke_fn_register_register);

#[cfg(feature = "v8")]
impl<_Args2: Copy, _Args5: Copy, V: Copy, T: Copy, U: Copy>
    Invoke2Registers<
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
        __invoke_register_register::<_Args2, _Args5, T, U, V>(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)> as InvokeRegister<Register, Register, *mut LoadContextSlot, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: Register, __args_4: Register, __args_5: *mut LoadContextSlot, __args_6: ZoneLabelRef) = __invoke_fn_register_load_context_slot);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)> as Invoke3Registers<RegisterSnapshot, MapRef, bool, optional<Register>, *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: Register, __args_4: Register, __args_5: RegisterSnapshot, __args_6: MapRef, __args_7: bool, __args_8: ZoneLabelRef, __args_9: optional<Register>) = __invoke_fn_fn_register_snapshot);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    InvokeRegister<T, Register, U, *mut V, *mut Option<unsafe fn(*mut MaglevAssembler, W, u8, X, *mut V)>>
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
        __invoke_register::<T, U, *mut V, W, X>(__args, __args_2, __args_3, __args_4, __args_5, __args_6)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)> as InvokeRegister<ZoneLabelRef, Register, Register, RegisterSnapshot, *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: Register, __args_5: Register, __args_6: RegisterSnapshot) = __invoke_register::<ZoneLabelRef, Register, RegisterSnapshot, usize, u8>);

#[cfg(feature = "v8")]
impl<_Args2: Copy>
    InvokeRegister<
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
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, usize)> as tuple::Invoke<Register, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, u8, usize)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: Register, __args_4: ZoneLabelRef) = __invoke_fn_register);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    InvokeWithArgs<T, U, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, u8, V, usize)>>
    for Option<unsafe fn(*mut MaglevAssembler, u8, V, usize)>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: T, __args_4: U, __args_5: ZoneLabelRef) {
        __invoke_fn::<T, U, ZoneLabelRef, u8, V, usize>(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)> as InvokeWithArgs<ZoneLabelRef, ZoneLabelRef, Register, *mut Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: ZoneLabelRef, __args_5: Register) = __invoke_fn::<ZoneLabelRef, ZoneLabelRef, Register, usize, usize, u8>);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)> as InvokeBuiltinStringPrototypeCharCodeOrCodePointAtMode<BuiltinStringPrototypeCharCodeOrCodePointAtMode, RegisterSnapshot, ZoneLabelRef, Register, Register, *mut Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: BuiltinStringPrototypeCharCodeOrCodePointAtMode, __args_4: RegisterSnapshot, __args_5: ZoneLabelRef, __args_6: Register, __args_7: Register, __args_8: Register) = __invoke_fn_maglev_assembler_zone_label_ref);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)> as InvokeWithArgs<*mut CheckValueEqualsString, ZoneLabelRef, DeoptimizeReason, *mut Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: *mut CheckValueEqualsString, __args_4: ZoneLabelRef, __args_5: DeoptimizeReason) = __invoke_fn_deoptimize_reason);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)> as Invoke2Registers<RegisterSnapshot, Register, Builtin, i32, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: RegisterSnapshot, __args_4: Register, __args_5: Builtin, __args_6: i32, __args_7: ZoneLabelRef) = __invoke_fn_register_snapshot_zone_label_ref);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)> as Invoke2Registers<RegisterSnapshot, Register, Builtin, Register, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: RegisterSnapshot, __args_4: Register, __args_5: Builtin, __args_6: Register, __args_7: ZoneLabelRef) = __invoke_fn_register_snapshot_zone_label_ref_2);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)> as Invoke2Registers<RegisterSnapshot, ZoneLabelRef, Register, Register, Register, *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: RegisterSnapshot, __args_4: ZoneLabelRef, __args_5: Register, __args_6: Register, __args_7: Register) = __invoke_fn_register_snapshot_register);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)> as Invoke2Registers<RegisterSnapshot, ZoneLabelRef, Register, Register, *mut MigrateMapIfNeeded, *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: RegisterSnapshot, __args_4: ZoneLabelRef, __args_5: Register, __args_6: Register, __args_7: *mut MigrateMapIfNeeded) = __invoke_fn_register_snapshot_migrate_map_if_needed);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)> as InvokeBuiltinStringPrototypeCharCodeOrCodePointAtMode<ZoneLabelRef, Register, i32, RegisterSnapshot, TrustedPointerTag, *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: Register, __args_5: i32, __args_6: Register, __args_7: RegisterSnapshot, __args_8: TrustedPointerTag) = __invoke_fn_maglev_assembler_i32);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)> as InvokeBuiltinStringPrototypeCharCodeOrCodePointAtMode<ZoneLabelRef, Register, i32, RegisterSnapshot, ValueIsCompressed, *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: Register, __args_5: i32, __args_6: Register, __args_7: RegisterSnapshot, __args_8: ValueIsCompressed) = __invoke_fn_maglev_assembler_i32_2);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)> as InvokeBuiltinStringPrototypeCharCodeOrCodePointAtMode<ZoneLabelRef, Register, Register, RegisterSnapshot, ValueIsCompressed, *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: Register, __args_5: Register, __args_6: Register, __args_7: RegisterSnapshot, __args_8: ValueIsCompressed) = __invoke_fn_maglev_assembler_register);

#[cfg(feature = "v8")]
impl<T: Copy>
    InvokeWithArgs<ZoneLabelRef, Register, *mut T, *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut T)>>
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
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)> as InvokeRegister<ZoneLabelRef, *mut CheckedInternalizedString, Register, Register, *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: *mut CheckedInternalizedString, __args_5: Register, __args_6: Register) = __invoke_fn_checked_internalized_string);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)> as InvokeRegister<ZoneLabelRef, *mut FunctionEntryStackCheck, Builtin, i32, *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: *mut FunctionEntryStackCheck, __args_5: Builtin, __args_6: i32) = __invoke_fn_function_entry_stack_check);

#[cfg(feature = "v8")]
impl<T: Copy, _Args6: Copy, U: Copy>
    Invoke2Registers<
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
        __invoke_zone_label_ref_ptr::<_Args6, T, U>(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)> as tuple::Invoke<ZoneLabelRef, *mut Node, *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: *mut Node) = __invoke_fn_zone_label_ref);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)> as InvokeWithArgs<ZoneLabelRef, *mut Node, ReduceInterruptBudgetType, *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut Node, i32)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: *mut Node, __args_5: ReduceInterruptBudgetType) = __invoke_fn_reduce_interrupt_budget_type);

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
        T: functional::Invoke<U, _Ret, *mut V, _Args1, 0, N>,
    {
        <T as functional::Invoke<U, _Ret, *mut V, _Args1, 0, N>>::__invoke(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call<T: Copy, U: Copy>(__args: T) -> _Ret
    where
        T: Invoke<_Ret, *mut U, 0>,
    {
        <T as Invoke<_Ret, *mut U, 0>>::__invoke(__args)
    }

    #[inline]
    pub unsafe fn __call_ref_3<_Args1: Copy, _Args2: Copy, _Args3: Copy, T: Copy>(
        __args: *mut T,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: _Args3,
    ) -> _Ret
    where
        T: CallWithStream<_Args1, _Args2, _Args3, _Ret>,
    {
        __invoke_4(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_ptr_std_function_adaptor_ref<T: Copy, U: Copy, V: Copy>(
        __args: StdFunctionAdaptor<T>,
        __args_2: *mut U,
    ) -> _Ret
    where
        StdFunctionAdaptor<T>: CallWithI8<*mut U, _Ret, *mut V>,
    {
        __invoke::<*mut V, _, _, _>(__args, __args_2)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_ptr_action_adaptor<T: Copy>(
        __args: ActionAdaptor<function_3<*mut T, _Ret>>,
        __args_2: *mut T,
    ) -> _Ret {
        __invoke_ref_8(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_ref_4<_Args1: Copy, _Args2: Copy, T: Copy>(
        __args: *mut T,
        __args_2: _Args1,
        __args_3: _Args2,
    ) -> _Ret
    where
        T: CallWithContext<_Args1, _Args2, _Ret>,
    {
        __invoke_ref_2::<_, _, _, _Ret>(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_2<_Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, T: Copy>(
        __args: *mut T,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: _Args3,
        __args_5: _Args4,
    ) -> _Ret
    where
        T: CallWithSmiValue<_Args1, _Args2, _Args3, _Args4, _Ret, 0>,
    {
        __invoke_ref::<_, _, _, _, _, _, 0>(__args, __args_2, __args_3, __args_4, __args_5)
    }

    #[inline]
    pub unsafe fn __call_fn<_Args1: Copy, _Args2: Copy>(
        __args: Option<unsafe fn(_Args1, _Args2) -> _Ret>,
        __args_2: _Args1,
        __args_3: _Args2,
    ) -> _Ret {
        __invoke_with_3_args_3(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_move<_Args1: Copy, T: Copy>(ret: *mut _Ret, __args: *mut T, __args_2: _Args1)
    where
        T: CallWithValue<_Ret, _Args1>,
    {
        __invoke_ref_move(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_ref_move<_Args1: Copy, _Args2: Copy, T: Copy>(
        __args: T,
        __args_2: _Args1,
        __args_3: _Args2,
    ) -> _Ret
    where
        T: CallWith2Args<_Args1, _Args2, _Ret>,
    {
        __invoke_ref_4(__args, __args_2, __args_3)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_std_function_adaptor<_Args2: Copy, T: Copy, U: Copy, V: Copy>(
        __args: StdFunctionAdaptor<T>,
        __args_2: *mut U,
        __args_3: V,
    ) -> _Ret
    where
        StdFunctionAdaptor<T>: algorithm::CallWithLhs<*mut U, V, _Ret, *mut Isolate, _Args2>,
    {
        __invoke_with_3_args::<_, _, _, _, *mut Isolate, _Args2>(__args, __args_2, __args_3)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_impl<_Args2: Copy, T: Copy>(
        __args: *mut ActionIgnoreArgs<ReturnActionImpl<T, _Ret>>,
        __args_2: *mut *mut Isolate,
        __args_3: *mut _Args2,
    ) -> _Ret {
        __invoke_impl(__args, __args_2, __args_3)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_move_2<_Args1: Copy, T: Copy, U: Copy, V: Copy>(__args: *mut T, __args_2: _Args1) -> _Ret
    where
        _Ret: New<U, V>,
        T: CallWithSeed<_Args1, U, 0, 0>,
    {
        <_Ret as New<U, V>>::new(__invoke_ref_7::<_, _, U, 0, 0>(__args, __args_2))
    }
}

impl __invoke_void_return_wrapper<i32> {
    #[inline]
    pub unsafe fn __call_bool_i32<T: Copy>(__args: *mut T, __args_2: i32, __args_3: i32, __args_4: *mut bool) -> i32
    where
        T: CallWithLhs,
    {
        __invoke_i32(__args, __args_2, __args_3, __args_4) as i32
    }
}

impl __invoke_void_return_wrapper<isize> {
    #[inline]
    pub unsafe fn __call_test_fast_api_calls_string_closure<T: Copy>(__args: *mut T) -> isize
    where
        T: Call<i32, 0>,
    {
        __invoke_with_arg::<_, i32, 0>(__args) as isize
    }

    #[inline]
    pub unsafe fn __call_bool_isize<T: Copy>(
        __args: *mut T,
        __args_2: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize
    where
        T: CallWithLhsUsize,
    {
        __invoke_isize(__args, __args_2, __args_3, __args_4) as isize
    }
}

impl<T: Copy> __invoke_void_return_wrapper<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __call_ref<U: Copy>(ret: *mut vector<T, allocator<T>>, __args: *mut U)
    where
        U: Call_3<vector<T, allocator<T>>>,
    {
        __invoke_with_arg_5(ret, __args);
    }
}

impl __invoke_void_return_wrapper<usize> {
    #[inline]
    pub unsafe fn __call_test_fast_api_calls_string_closure<T: Copy>(__args: *mut T) -> usize
    where
        T: Call<i32, 0>,
    {
        __invoke_with_arg::<_, i32, 0>(__args) as usize
    }

    #[inline]
    pub unsafe fn __call_ref<T: Copy>(__args: T) -> usize
    where
        T: Call_4<usize>,
    {
        __invoke_with_arg_7(__args)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<MaybeLocal<v8_object::Object>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_isolate<T: Copy>(
        __args: StdFunctionAdaptor<T>,
        __args_2: *mut Isolate,
    ) -> MaybeLocal<v8_object::Object>
    where
        T: gmock_actions::Call<Local<v8_object::Object>>,
    {
        MaybeLocal::from_local(__invoke::<_, _, _, Local<v8_object::Object>>(__args, __args_2))
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> __invoke_void_return_wrapper<TNode<T>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_ref_2<U: Copy, V: Copy>(__args: *mut U) -> TNode<T>
    where
        U: Call<CodeAssemblerCheckedNode<V, true>, 0>,
    {
        CodeAssemblerCheckedNode::to_t_node(&mut __invoke_with_arg::<U, CodeAssemblerCheckedNode<V, true>, 0>(__args))
    }

    #[inline]
    pub unsafe fn __call_ref<U: Copy, V: Copy>(__args: *mut U) -> TNode<T>
    where
        TNode<T>: New<TNode<V>, V>,
        U: Call<TNode<V>, 0>,
    {
        <TNode<T> as New<TNode<V>, V>>::new(__invoke_with_arg::<_, TNode<V>, 0>(__args))
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<TNode<HeapObject>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_ref_context<T: Copy>(
        __args: *mut T,
        __args_2: TNode<Context>,
        __args_3: TNode<HeapObject>,
    ) -> TNode<HeapObject>
    where
        T: CallWithContext<TNode<Context>, TNode<HeapObject>, CodeAssemblerCheckedNode<Object, true>>,
    {
        CodeAssemblerCheckedNode::to_t_node(&mut __invoke_ref_2::<
            T,
            TNode<Context>,
            TNode<HeapObject>,
            CodeAssemblerCheckedNode<Object, true>,
        >(__args, __args_2, __args_3))
    }
}

#[cfg(not(feature = "libv8.so"))]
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
        T: CallWithStream<TNode<Smi>, TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, TNode<U>>,
    {
        <TNode<Object> as New<TNode<U>, U>>::new(__invoke_4::<_, _, _, _, TNode<U>>(
            __args, __args_2, __args_3, __args_4,
        ))
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<TNode<Number>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_code_assembler_label<const N: u8, const M: i32>(
        __args: *mut UnaryOpAssemblerImplIncrementOrDecrementClosure<N>,
        __args_2: TNode<Smi>,
        __args_3: *mut TypedCodeAssemblerVariable<Smi>,
        __args_4: *mut CodeAssemblerLabel,
        __args_5: *mut TypedCodeAssemblerVariable<Float64T>,
    ) -> TNode<Number> {
        TNode::from_t_node_smi(__invoke_ref::<_, _, _, _, _, _, M>(__args, __args_2, __args_3, __args_4, __args_5))
    }
}

pub trait Invoke<T, _Args0, const N: u16>: Sized {
    unsafe fn __invoke(__args: Self) -> T;
}

impl<T: Copy, _Args1: Copy, _Args2: Copy, _Ret: Copy>
    CallWith3ArgsAddClosure<*mut T, _Args1, _Args2, _Ret, *mut T, _Args1, _Args2> for __invoke_void_return_wrapper<_Ret>
where
    T: CallWithContext<_Args1, _Args2, _Ret>,
{
    #[inline(always)]
    unsafe fn __call(__args: *mut T, __args_2: _Args1, __args_3: _Args2) -> _Ret {
        __invoke_void_return_wrapper::<_Ret>::__call_ref_4::<_Args1, _Args2, T>(__args, __args_2, __args_3)
    }
}

impl<_Args1: Copy, _Args2: Copy, _Ret: Copy>
    CallWith3ArgsAddClosure<
        Option<unsafe fn(_Args1, _Args2) -> _Ret>,
        _Args1,
        _Args2,
        _Ret,
        *mut Option<unsafe fn(_Args1, _Args2) -> _Ret>,
        _Args1,
        _Args2,
    > for __invoke_void_return_wrapper<_Ret>
{
    #[inline(always)]
    unsafe fn __call(__args: Option<unsafe fn(_Args1, _Args2) -> _Ret>, __args_2: _Args1, __args_3: _Args2) -> _Ret {
        __invoke_void_return_wrapper::<_Ret>::__call_fn::<_Args1, _Args2>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, _Ret: Copy, _Args2: Copy>
    CallWith3ArgsAddClosure<StdFunctionAdaptor<T>, *mut U, V, _Ret, *mut StdFunctionAdaptor<T>, *mut Isolate, _Args2>
    for __invoke_void_return_wrapper<_Ret>
where
    StdFunctionAdaptor<T>: algorithm::CallWithLhs<*mut U, V, _Ret, *mut Isolate, _Args2>,
{
    #[inline(always)]
    unsafe fn __call(__args: StdFunctionAdaptor<T>, __args_2: *mut U, __args_3: V) -> _Ret {
        __invoke_void_return_wrapper::<_Ret>::__call_std_function_adaptor::<_Args2, T, U, V>(__args, __args_2, __args_3)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeVoidReturnWrapperVoid {
    pub _empty: u8,
}

impl InvokeVoidReturnWrapperVoid {
    #[inline]
    pub unsafe fn __call_void_2<T: Copy>(__args: *mut T)
    where
        T: Call_2,
    {
        __invoke_with_arg_2(__args);
    }

    #[inline]
    pub unsafe fn __call_ref<_Args1: Copy, _Args2: Copy, T: Copy>(__args: *mut T, __args_2: _Args1, __args_3: _Args2)
    where
        T: baseline_compiler::Call<_Args1, _Args2>,
    {
        __invoke_ref_3(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call<_Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(__args: T, __args_2: U)
    where
        T: InvokeCloneElementsOfFixedArrayClosure<U, *mut V, _Args1, W>,
    {
        <T as InvokeCloneElementsOfFixedArrayClosure<U, *mut V, _Args1, W>>::__invoke(__args, __args_2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __call_move<_Args1: Copy, T: Copy, U: Copy, V: Copy>(__args: *mut T, __args_2: _Args1)
    where
        T: CallWithRet<U>,
        U: New<_Args1, V>,
    {
        __invoke_ref_move_2::<_, _, U, V>(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_void<_Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, T: Copy, U: Copy>(
        __args: T,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: _Args3,
        __args_5: _Args4,
    ) where
        T: InvokeFn<_Args1, _Args2, _Args3, _Args4, *mut U>,
    {
        <T as InvokeFn<_Args1, _Args2, _Args3, _Args4, *mut U>>::__invoke(
            __args, __args_2, __args_3, __args_4, __args_5,
        );
    }

    #[inline]
    pub unsafe fn __call_true<_Args1: Copy, _Args2: Copy, _Args3: Copy, T: Copy>(
        __args: *mut T,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: _Args3,
    ) where
        T: js_weak_refs::Call<_Args1, _Args2, _Args3>,
    {
        __invoke_5(__args, __args_2, __args_3, __args_4);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_name<T: Copy>(__args: *mut T, __args_2: TNode<Name>, __args_3: *mut function_2<TNode<Object>>)
    where
        T: CallWithKey,
    {
        __invoke_fn_function(__args, __args_2, __args_3);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_js_any_not_smi_ref<T: Copy, U: Copy>(
        __args: *mut T,
        __args_2: TNode<JSAnyNotSmi>,
        __args_3: TNode<JSAnyNotSmi>,
        __args_4: TNode<Map>,
        __args_5: TNode<Int32T>,
        __args_6: TNode<U>,
        __args_7: *mut CodeAssemblerLabel,
        __args_8: *mut CodeAssemblerLabel,
    ) where
        T: CallWithReceiver<U>,
    {
        __invoke_js_any_not_smi_ref(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_js_any_not_smi_has_property_closure<T: Copy, U: Copy>(
        __args: *mut T,
        __args_2: TNode<JSAnyNotSmi>,
        __args_3: TNode<JSAnyNotSmi>,
        __args_4: TNode<Map>,
        __args_5: TNode<Int32T>,
        __args_6: TNode<U>,
        __args_7: *mut CodeAssemblerLabel,
        __args_8: *mut CodeAssemblerLabel,
    ) where
        T: CallWithReceiverHeapObject<U>,
    {
        __invoke_js_any_not_smi_has_property_closure(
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
        T: CallWithMode,
    {
        __invoke_string(__args, __args_2, __args_3, __args_4);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_move_2<_Args1: Copy, T: Copy>(__args: *mut T, __args_2: *mut _Args1)
    where
        _Args1: rt::Destroy + NewWithZone<*mut _Args1, (), false, (), (), false>,
        T: CallWithCompiledWasmModule<_Args1>,
    {
        __invoke_ref_move_3(__args, __args_2);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_native_module<T: Copy, U: Copy>(__args: *mut T, __args_2: U)
    where
        T: CallWithModule,
        shared_ptr<NativeModule>: NewWithZone<U, (), false, (), (), false>,
    {
        __invoke_ref_native_module::<T, U>(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_void_3<T: Copy>(__args: T)
    where
        T: Call_6,
    {
        __invoke_with_arg_8(__args);
    }
}

pub trait InvokeCloneElementsOfFixedArrayClosure<T, _Args0, _Args1, U>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T);
}

pub trait InvokeFn<_Args1, _Args2, _Args3, _Args4, _Args0>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2, __args_4: _Args3, __args_5: _Args4);
}

pub trait CallWith3ArgsAddClosure<T, U, V, _Ret, _Args0, _Args1, _Args2>: Sized {
    unsafe fn __call(__args: T, __args_2: U, __args_3: V) -> _Ret;
}

#[inline]
pub unsafe fn __invoke_r_ref_2<_Ret: Copy, _Args1: Copy, T: Copy, U: Copy, V: Copy, const N: i32>(
    __args: T,
    __args_2: U,
) -> _Ret
where
    T: functional::Invoke<U, _Ret, *mut V, _Args1, 0, N>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_3::<_Args1, T, U, V, N>(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r<_Ret: Copy, T: Copy, U: Copy>(__args: T) -> _Ret
where
    T: Invoke<_Ret, *mut U, 0>,
{
    __invoke_void_return_wrapper::<_Ret>::__call::<T, U>(__args)
}

#[inline]
pub unsafe fn __invoke_r_ref<_Ret: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, T: Copy>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
) -> _Ret
where
    T: CallWithStream<_Args1, _Args2, _Args3, _Ret>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_ref_3::<_Args1, _Args2, _Args3, T>(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_r_std_function_adaptor<_Ret: Copy, T: Copy, U: Copy, V: Copy>(
    __args: StdFunctionAdaptor<T>,
    __args_2: *mut U,
) -> _Ret
where
    StdFunctionAdaptor<T>: CallWithI8<*mut U, _Ret, *mut V>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_ptr_std_function_adaptor_ref::<T, U, V>(__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_r_action_adaptor<_Ret: Copy, T: Copy>(
    __args: ActionAdaptor<function_3<*mut T, _Ret>>,
    __args_2: *mut T,
) -> _Ret {
    __invoke_void_return_wrapper::__call_ptr_action_adaptor(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_3<_Ret: Copy, _Args1: Copy, _Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    __args: T,
    __args_2: U,
    __args_3: V,
) -> _Ret
where
    __invoke_void_return_wrapper<_Ret>: CallWith3ArgsAddClosure<T, U, V, _Ret, *mut W, _Args1, _Args2>,
{
    <__invoke_void_return_wrapper<_Ret> as CallWith3ArgsAddClosure<T, U, V, _Ret, *mut W, _Args1, _Args2>>::__call(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_r_2<_Ret: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, T: Copy>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) -> _Ret
where
    T: CallWithSmiValue<_Args1, _Args2, _Args3, _Args4, _Ret, 0>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_2::<_Args1, _Args2, _Args3, _Args4, T>(
        __args, __args_2, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __invoke_r_i32<T: Copy>(__args: *mut T, __args_2: i32, __args_3: i32, __args_4: *mut bool) -> i32
where
    T: CallWithLhs,
{
    __invoke_void_return_wrapper::__call_bool_i32(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_isize<T: Copy>(__args: *mut T) -> isize
where
    T: Call<i32, 0>,
{
    __invoke_void_return_wrapper::<isize>::__call_test_fast_api_calls_string_closure(__args)
}

#[inline]
pub unsafe fn __invoke_r_isize_2<T: Copy>(
    __args: *mut T,
    __args_2: isize,
    __args_3: isize,
    __args_4: *mut bool,
) -> isize
where
    T: CallWithLhsUsize,
{
    __invoke_void_return_wrapper::__call_bool_isize(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_ref_move_2<_Ret: Copy, _Args1: Copy, T: Copy>(ret: *mut _Ret, __args: *mut T, __args_2: _Args1)
where
    T: CallWithValue<_Ret, _Args1>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_move::<_Args1, T>(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_vector<T: Copy, U: Copy>(ret: *mut vector<T, allocator<T>>, __args: *mut U)
where
    U: Call_3<vector<T, allocator<T>>>,
{
    __invoke_void_return_wrapper::<vector<T, allocator<T>>>::__call_ref::<U>(ret, __args);
}

#[inline]
pub unsafe fn __invoke_r_move<_Ret: Copy, _Args1: Copy, _Args2: Copy, T: Copy>(
    __args: T,
    __args_2: _Args1,
    __args_3: _Args2,
) -> _Ret
where
    T: CallWith2Args<_Args1, _Args2, _Ret>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_ref_move::<_Args1, _Args2, T>(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_usize_test_fast_api_calls_string_closure<T: Copy>(__args: *mut T) -> usize
where
    T: Call<i32, 0>,
{
    __invoke_void_return_wrapper::<usize>::__call_test_fast_api_calls_string_closure(__args)
}

#[inline]
pub unsafe fn __invoke_r_usize_ref<T: Copy>(__args: T) -> usize
where
    T: Call_4<usize>,
{
    __invoke_void_return_wrapper::<usize>::__call_ref(__args)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_r_isolate<_Ret: Copy, _Args2: Copy, T: Copy>(
    __args: *mut ActionIgnoreArgs<ReturnActionImpl<T, _Ret>>,
    __args_2: *mut *mut Isolate,
    __args_3: *mut _Args2,
) -> _Ret {
    __invoke_void_return_wrapper::__call_impl(__args, __args_2, __args_3)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_ref_move<_Ret: Copy, _Args1: Copy, T: Copy, U: Copy, V: Copy>(
    __args: *mut T,
    __args_2: _Args1,
) -> _Ret
where
    _Ret: New<U, V>,
    T: CallWithSeed<_Args1, U, 0, 0>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_move_2::<_Args1, T, U, V>(__args, __args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_r_test_body_closure<T: Copy>(
    __args: StdFunctionAdaptor<T>,
    __args_2: *mut Isolate,
) -> MaybeLocal<v8_object::Object>
where
    T: gmock_actions::Call<Local<v8_object::Object>>,
{
    __invoke_void_return_wrapper::__call_isolate(__args, __args_2)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_t_node_2<T: Copy, U: Copy, V: Copy>(__args: *mut T) -> TNode<U>
where
    T: Call<CodeAssemblerCheckedNode<V, true>, 0>,
{
    __invoke_void_return_wrapper::__call_ref_2::<_, V>(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_r_t_node<T: Copy, U: Copy, V: Copy>(__args: *mut T) -> TNode<U>
where
    TNode<U>: New<TNode<V>, V>,
    T: Call<TNode<V>, 0>,
{
    __invoke_void_return_wrapper::<TNode<U>>::__call_ref::<T, V>(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_heap_object<T: Copy>(
    __args: *mut T,
    __args_2: TNode<Context>,
    __args_3: TNode<HeapObject>,
) -> TNode<HeapObject>
where
    T: CallWithContext<TNode<Context>, TNode<HeapObject>, CodeAssemblerCheckedNode<Object, true>>,
{
    __invoke_void_return_wrapper::__call_ref_context(__args, __args_2, __args_3)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_smi_t_node<T: Copy, U: Copy>(
    __args: *mut T,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: *mut TypedCodeAssemblerVariable<Smi>,
) -> TNode<Object>
where
    TNode<Object>: New<TNode<U>, U>,
    T: CallWithStream<TNode<Smi>, TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, TNode<U>>,
{
    __invoke_void_return_wrapper::__call_smi::<_, U>(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_smi_typed_code_assembler_variable<const N: u8, const M: i32>(
    __args: *mut UnaryOpAssemblerImplIncrementOrDecrementClosure<N>,
    __args_2: TNode<Smi>,
    __args_3: *mut TypedCodeAssemblerVariable<Smi>,
    __args_4: *mut CodeAssemblerLabel,
    __args_5: *mut TypedCodeAssemblerVariable<Float64T>,
) -> TNode<Number> {
    __invoke_void_return_wrapper::__call_code_assembler_label::<_, M>(__args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __invoke_r_void<T: Copy>(__args: *mut T)
where
    T: Call_2,
{
    InvokeVoidReturnWrapperVoid::__call_void_2(__args);
}

#[inline]
pub unsafe fn __invoke_r_void_4<_Args1: Copy, _Args2: Copy, T: Copy>(__args: *mut T, __args_2: _Args1, __args_3: _Args2)
where
    T: baseline_compiler::Call<_Args1, _Args2>,
{
    InvokeVoidReturnWrapperVoid::__call_ref(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_ref_void_2<_Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(__args: T, __args_2: U)
where
    T: InvokeCloneElementsOfFixedArrayClosure<U, *mut V, _Args1, W>,
{
    InvokeVoidReturnWrapperVoid::__call::<_Args1, T, _, V, W>(__args, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_r_ref_void_4<_Args1: Copy, T: Copy, U: Copy, V: Copy>(__args: *mut T, __args_2: _Args1)
where
    T: CallWithRet<U>,
    U: New<_Args1, V>,
{
    InvokeVoidReturnWrapperVoid::__call_move::<_, _, U, V>(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_3<_Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, T: Copy, U: Copy>(
    __args: T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) where
    T: InvokeFn<_Args1, _Args2, _Args3, _Args4, *mut U>,
{
    InvokeVoidReturnWrapperVoid::__call_void::<_, _, _, _, T, U>(__args, __args_2, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_r_ref_void<_Args1: Copy, _Args2: Copy, _Args3: Copy, T: Copy>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
) where
    T: js_weak_refs::Call<_Args1, _Args2, _Args3>,
{
    InvokeVoidReturnWrapperVoid::__call_true(__args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_fn<T: Copy>(__args: *mut T, __args_2: TNode<Name>, __args_3: *mut function_2<TNode<Object>>)
where
    T: CallWithKey,
{
    InvokeVoidReturnWrapperVoid::__call_name(__args, __args_2, __args_3);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_js_any_not_smi_ref<T: Copy, U: Copy>(
    __args: *mut T,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<U>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) where
    T: CallWithReceiver<U>,
{
    InvokeVoidReturnWrapperVoid::__call_js_any_not_smi_ref(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_js_any_not_smi_has_property_closure<T: Copy, U: Copy>(
    __args: *mut T,
    __args_2: TNode<JSAnyNotSmi>,
    __args_3: TNode<JSAnyNotSmi>,
    __args_4: TNode<Map>,
    __args_5: TNode<Int32T>,
    __args_6: TNode<U>,
    __args_7: *mut CodeAssemblerLabel,
    __args_8: *mut CodeAssemblerLabel,
) where
    T: CallWithReceiverHeapObject<U>,
{
    InvokeVoidReturnWrapperVoid::__call_js_any_not_smi_has_property_closure(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_r_string<T: Copy>(
    __args: *mut T,
    __args_2: VariableMode,
    __args_3: Handle<String>,
    __args_4: Handle<Object>,
) where
    T: CallWithMode,
{
    InvokeVoidReturnWrapperVoid::__call_variable_mode(__args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_r_ref_void_3<_Args1: Copy, T: Copy>(__args: *mut T, __args_2: *mut _Args1)
where
    _Args1: rt::Destroy + NewWithZone<*mut _Args1, (), false, (), (), false>,
    T: CallWithCompiledWasmModule<_Args1>,
{
    InvokeVoidReturnWrapperVoid::__call_move_2(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_r_ref_void_native_module<T: Copy, U: Copy>(__args: *mut T, __args_2: U)
where
    T: CallWithModule,
    shared_ptr<NativeModule>: NewWithZone<U, (), false, (), (), false>,
{
    InvokeVoidReturnWrapperVoid::__call_native_module::<T, U>(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_2<T: Copy>(__args: T)
where
    T: Call_6,
{
    InvokeVoidReturnWrapperVoid::__call_void_3(__args);
}

#[cfg(feature = "unittests")]
rt::forward!(*mut CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure as InvokeR<i32, isize, f32, f64, f64, 0>: __invoke_r(__args: Self, __args_2: i32, __args_3: isize, __args_4: f32, __args_5: f64) -> f64 = __invoke_r_2::<f64, i32, isize, f32, f64, CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure>);
#[cfg(feature = "builtins")]
rt::forward!(*mut UnaryOpAssemblerImplNegateClosure as InvokeR<TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, *mut CodeAssemblerLabel, *mut TypedCodeAssemblerVariable<Float64T>, TNode<Number>, 0>: __invoke_r(__args: Self, __args_2: TNode<Smi>, __args_3: *mut TypedCodeAssemblerVariable<Smi>, __args_4: *mut CodeAssemblerLabel, __args_5: *mut TypedCodeAssemblerVariable<Float64T>) -> TNode<Number> = __invoke_r_2::<TNode<Number>, TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, *mut CodeAssemblerLabel, *mut TypedCodeAssemblerVariable<Float64T>, UnaryOpAssemblerImplNegateClosure>);

#[cfg(feature = "builtins")]
impl<const N: u8, const M: i32>
    InvokeR<
        TNode<Smi>,
        *mut TypedCodeAssemblerVariable<Smi>,
        *mut CodeAssemblerLabel,
        *mut TypedCodeAssemblerVariable<Float64T>,
        TNode<Number>,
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
    ) -> TNode<Number> {
        __invoke_r_smi_typed_code_assembler_variable::<N, M>(__args, __args_2, __args_3, __args_4, __args_5)
    }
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
) -> __map_value_compare<_ArgumentType, pair<_ArgumentType, T>, LessVoid> {
    __map_value_compare::new()
}

pub unsafe fn __as_transparent_less<_ArgumentType: Copy>(p1: less<_ArgumentType>) -> LessVoid { rt::zeroed!(LessVoid) }

impl<_ArgumentType: Copy, T: Copy>
    AsTransparent<__map_value_compare<_ArgumentType, pair<_ArgumentType, T>, LessVoid>, _ArgumentType>
    for __map_value_compare<_ArgumentType, pair<_ArgumentType, T>, less<_ArgumentType>>
{
    #[inline(always)]
    unsafe fn __as_transparent(p1: Self) -> __map_value_compare<_ArgumentType, pair<_ArgumentType, T>, LessVoid> {
        __as_transparent::<_ArgumentType, T>(p1)
    }
}

impl<_ArgumentType: Copy> AsTransparent<LessVoid, _ArgumentType> for less<_ArgumentType> {
    #[inline(always)]
    unsafe fn __as_transparent(p1: Self) -> LessVoid { __as_transparent_less::<_ArgumentType>(p1) }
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
