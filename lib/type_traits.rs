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

use crate::include::v8_maybe::Destroy;
use crate::lib::{algorithm, functional, tuple};
use crate::lib::algorithm::{
    CallWithContext, CallWithOps, Eq, EqDebugSideTableEntry, EqWithX, FindGenericClosure, InvokeDerefClosure,
    InvokeI32, InvokeMutateClosure, InvokeMutateClosureMut, InvokeVoid, InvokeVoidI32, LessVoid, __equal_to,
};
use crate::lib::array::array;
use crate::lib::functional::{EqualToVoid, InvokeDumpClosure, RangesLess, __identity, identity, less};
use crate::lib::map::__map_value_compare;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::tree::AsTransparent;
use crate::lib::tuple::{InvokeGetArgumentValuesAsTupleClosure, TupleI32_2, tuple_12, tuple_1_2, tuple_6, tuple_7};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::iterator;
use crate::src::base::string_format::{FormattedStringPart, FormattedStringPartI8};
use crate::src::baseline::baseline_compiler;
use crate::src::common::globals::VariableMode;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::js_weak_refs;
#[cfg(feature = "builtins")]
use crate::src::ic::unary_op_assembler::{
    UnaryOpAssemblerImplIncrementOrDecrementClosure, UnaryOpAssemblerImplNegateClosure,
};
#[cfg(feature = "fuzzers")]
use crate::test_::fuzzer::copies::lib::type_traits::{
    __invoke_equal_to_i32, __invoke_equal_to_string, __invoke_not_equal_to_i32, __invoke_not_equal_to_string,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::{BuilderSlot, PrivateName};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "redline")]
use crate::experimental::redline::generators::members::ClassMemberPlanMember;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders;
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
#[cfg(feature = "torque_base")]
use crate::src::torque::types::Type;
#[cfg(feature = "unittests")]
use crate::lib::tuple::TupleI8Variant;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::operations::{A0, A11F8, B0, B0100, C1, D0100};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::logging_unittest::TestClass1;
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
    IS_SAME_V_D0_D0100_STATIC, IS_SAME_V_D0_VOID_STATIC, __invoke_isolate, __invoke_node, __invoke_object,
    __invoke_test_class1, __invoke_usize_impl, __invoke_usize_once_impl,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::c_wasm_entry_unittest::CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::register_absl_fuzzing_mocks;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImplInput;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::CallWithObject;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prog::Prog;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::re2::RE2;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::lib::variant;
#[cfg(feature = "v8")]
use crate::lib::functional::{InvokeMember, __bind_front_t, __perfect_forward_impl};
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::TemporalError;
#[cfg(feature = "v8")]
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err,
Ok};
#[cfg(feature = "v8")]
use crate::lib::tuple::{
    InvokeBuiltinStringPrototypeCharCodeOrCodePointAtMode, InvokeRegister, InvokeRegisterRegister,
    InvokeRegisterRegisterRegister, InvokeWithArgs,
};
#[cfg(feature = "v8")]
use crate::lib::variant::{DestroyClosure, __alt, __convert_to_bool, __traits_2, monostate};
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
use crate::src::compiler::backend::register_allocator::{
    InactiveLiveRangeOrdering, LifetimePosition, LiveRange, LiveRangeOrdering, TopLevelLiveRange, UseInterval,
    UsePosition,
};
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{JSFunctionRef, MapRef};
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::EffectHandler;
#[cfg(feature = "v8")]
use crate::src::copies::lib::type_traits;
#[cfg(feature = "v8")]
use crate::src::copies::lib::type_traits::{
    __invoke_binary_operation_hint, __invoke_builtin_string_prototype_char_code_or_code_point_at_mode,
    __invoke_canonical_type, __invoke_canonical_value_type, __invoke_check_value_equals_string,
    __invoke_compare_operation_hint, __invoke_debug_side_table_entry, __invoke_live_range, __invoke_monostate,
    __invoke_object_conversion, __invoke_register_maglev_assembler, __invoke_register_map_ref,
    __invoke_register_register_snapshot, __invoke_register_snapshot_migrate_map_if_needed,
    __invoke_register_snapshot_register_zone_label_ref, __invoke_register_snapshot_zone_label_ref_i32,
    __invoke_register_snapshot_zone_label_ref_register, __invoke_source_position_tuple, __invoke_top_level_live_range,
    __invoke_u32_ref, __invoke_u8_equal_to, __invoke_usize, __invoke_zone_label_ref_builtin,
    __invoke_zone_label_ref_fn, __invoke_zone_label_ref_i32_trusted_pointer_tag,
    __invoke_zone_label_ref_i32_value_is_compressed, __invoke_zone_label_ref_reduce_interrupt_budget_type,
    __invoke_zone_label_ref_register_checked_internalized_string, __invoke_zone_label_ref_register_register,
};
#[cfg(feature = "v8")]
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
#[cfg(feature = "v8")]
use crate::src::heap::local_heap;
#[cfg(feature = "v8")]
use crate::src::heap::allocation_observer::AllocationObserverCounter;
#[cfg(feature = "v8")]
use crate::src::heap::local_heap::{ExecuteMainThreadWhileParkedClosure, ExecuteWhileParkedClosure};
#[cfg(feature = "v8")]
use crate::src::inspector::v8_debugger_agent_impl::CachedScript;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_assembler::{MaglevAssembler, ValueIsCompressed, ZoneLabelRef};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_cse::HashNodeClosure;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    BuiltinStringPrototypeCharCodeOrCodePointAtMode, CheckType, CheckValueEqualsString, CheckedInternalizedString,
    FunctionEntryStackCheck, LoadContextSlot, MigrateMapIfNeeded, RegisterSnapshot, StoreContextSlotWithWriteBarrier,
    ToNumberOrNumeric, ValueNode,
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
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{CpuProfile, SourcePositionTuple};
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
use crate::src::regexp::regexp_interpreter::RawMatchClosure_56;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
#[cfg(feature = "v8")]
use crate::src::wasm::canonical_types::{CanonicalEquality, CanonicalType};
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::CatchCase;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_debug::{DebugSideTableEntry, EntryPositionLess};
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::StableSortClosure;
#[cfg(feature = "v8")]
use crate::third_party::inspector_protocol::crdtp::dispatch::FirstLessThan;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::{Maybe, NewWithZone};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{InvokeR, function_2, function_3, function_4, function_6, not_equal_to, plus};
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
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    ActionIgnoreArgs, OnceAction, OnceActionIgnoreIncomingArguments, OnceActionIgnoreIncomingArgumentsU32, OnceImpl,
    ReturnActionImpl, StdFunctionAdaptor,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_array_buffer::SharedArrayBuffer;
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
use crate::include::v8_unwinder::MemoryRange;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    GenericConstructClosure, InvokeNotEqualTo, UnionAvailable, __copy_constructor, __move_constructor, __traits_4,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::{Float64T, Int32T, IntPtrT};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::code_assembler::{CodeAssemblerCheckedNode, CodeAssemblerLabel, TypedCodeAssemblerVariable};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::graph_reducer::Reduction;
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
use crate::src::objects::tagged::TaggedObject;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::{JSAny, JSAnyNotSmi, Number};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_code_manager::NativeModule;
#[cfg(feature = "libv8.so")]
use crate::test_::cctest::test_api::Call;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integral_constant<_Tp> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type false_type = integral_constant<bool>;

impl false_type {
    #[inline]
    pub unsafe fn to_bool<const V: bool>(self) -> bool { V }
}

impl integral_constant<usize> {
    #[inline]
    pub unsafe fn to_usize<const V: usize>(self) -> usize { V }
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

#[cfg(not(feature = "libv8.so"))]
pub trait Call<T, const N: u16, U, V>: Sized {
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

#[cfg(not(feature = "libv8.so"))]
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
    Y,
    Z,
    T2,
>: Sized
{
    unsafe fn call(this: *const Self, __args: T, __args_2: U, __args_3: V) -> W;
}

#[cfg(not(feature = "libv8.so"))]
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

pub trait Call_4: Sized {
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

pub trait CallWithA: Sized {
    unsafe fn call(this: *const Self, a: usize, b: usize) -> bool;
}

pub trait CallWithPrefix<T>: Sized {
    unsafe fn call(this: *const Self, prefix: *const T) -> bool;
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

#[inline]
pub unsafe fn __invoke_ref_7<T: Copy, U: Copy, V: Copy, const N: usize, const M: i32>(__args: *mut T, __args_2: U) -> V
where
    T: CallWithSeed<U, V, N, M>,
{
    <T as CallWithSeed<U, V, N, M>>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3<T: Copy>(__args: *mut T)
where
    T: Call_2,
{
    <T as Call_2>::call(__args);
}

#[inline]
pub unsafe fn __invoke_ref<T: Copy, U: Copy>(ret: *mut T, __args: *mut U)
where
    U: Call_3<T>,
{
    <U as Call_3<T>>::call(ret, __args);
}

#[inline]
pub unsafe fn __invoke_2<T: Copy, U: Copy, const N: u16, V: Copy, W: Copy>(__args: *mut T) -> U
where
    T: Call<U, N, V, W>,
{
    <T as Call<U, N, V, W>>::call(__args)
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
pub unsafe fn __invoke_ref_4<T: Copy, U: Copy, V: Copy, W: Copy>(__args: *mut T, __args_2: U, __args_3: V) -> W
where
    T: CallWithContext<U, V, W>,
{
    <T as CallWithContext<U, V, W>>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_closure_7(__args: impl Fn(usize) -> bool + Copy, __args_2: usize) -> bool { __args(__args_2) }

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
pub unsafe fn __invoke_ref_5<T: Copy, _Args1: Copy, _Args2: Copy>(__args: *mut T, __args_2: _Args1, __args_3: _Args2)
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
pub unsafe fn __invoke_17<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: u8, const M: u8, const K: i32>(
    __args: *mut T,
    __args_2: U,
) -> V
where
    T: CallWithArgsAndArgs<U, V, W, X, N, M, K>,
{
    <T as CallWithArgsAndArgs<U, V, W, X, N, M, K>>::call(__args, __args_2)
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
pub unsafe fn __invoke_13<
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
pub unsafe fn __invoke_18<T: Copy, U: Copy, V: Copy>(__args: *mut T, __args_2: U)
where
    T: CallWithArgs<U, V>,
{
    <T as CallWithArgs<U, V>>::call(__args, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_ref_move_2<T: Copy, _Args1: Copy, U: Copy, V: Copy>(__args: *mut T, __args_2: _Args1)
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
pub unsafe fn __invoke_9<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy>(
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
    <T as CallWithKey>::call(__args, __args_2, &mut rt::scoped(function_2::<TNode<Object>>::new_move(__args_3)).0);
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
pub unsafe fn __invoke_closure_8(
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
pub unsafe fn __invoke_closure_4(__args: impl Fn(MapRef) -> bool + Copy, __args_2: MapRef) -> bool { __args(__args_2) }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __invoke<T: Copy, U: Copy, V: Copy, const N: i32, W: Copy, const M: i32, const K: usize, const L: usize>(
    __args: *mut T,
    __args_2: U,
) where
    T: CallWithAlt<U, V, N, W, M, L>,
{
    <T as CallWithAlt<U, V, N, W, M, L>>::call(__args, __args_2);
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __invoke_7<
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
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
>(
    __args: *mut _Args0,
    __args_2: T,
    __args_3: U,
    __args_4: V,
) -> W
where
    _Args0: CallWith3Args<T, U, V, W, X, Y, Z, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, T2, T2_2, T2_3, T2_4>,
{
    <_Args0 as CallWith3Args<T, U, V, W, X, Y, Z, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, T2, T2_2, T2_3, T2_4>>::call(
        __args, __args_2, __args_3, __args_4,
    )
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __invoke_move_7<T: Copy, _Args0: Copy, U: Copy, V: Copy>(ret: *mut T, __args: *mut _Args0, __args_2: U)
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
pub unsafe fn __invoke_8<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, U: Copy>(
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
pub unsafe fn __invoke_closure_2(__args: impl Fn(u8) -> bool + Copy, __args_2: u8) -> bool { __args(__args_2) }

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
        DirectHandle::<String>::from_handle(__args_3),
        DirectHandle::<Object>::from_handle(__args_4),
    );
}

#[inline]
pub unsafe fn __invoke_19<T: Copy, U: Copy, V: Copy, const N: u16, W: Copy, X: Copy>(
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
pub unsafe fn __invoke_ref_2<T: Copy>(__args: *mut T)
where
    T: Call_4,
{
    <T as Call_4>::call(__args);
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
pub unsafe fn __invoke_ref_3<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, U: Copy, const N: i32>(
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
pub unsafe fn __invoke_deoptimize_reason<T: Copy, _Args1: Copy, const N: u16>(
    __args: *mut HashNodeClosure<T>,
    __args_2: *mut _Args1,
    __args_3: *mut DeoptimizeReason,
) -> usize {
    HashNodeClosure::<T>::call_deoptimize_reason::<_Args1, N>(__args, __args_2, __args_3)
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
pub unsafe fn __invoke_ref_move<T: Copy, U: Copy, _Args1: Copy>(ret: *mut T, __args: *mut U, __args_2: _Args1)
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
pub unsafe fn __invoke_10<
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
    GetArgumentValuesAsTupleClosure::<T>::call_bytecode_operand_names_operand::<U, V, W, N, M, K, L>(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_move_6<T: Copy, _Args0: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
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
    GetArgumentValuesAsTupleClosure::<T>::call_3::<U, N, M>(__args, __args_2)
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
) -> TupleI32_2<i16, *const u8, u32> {
    RawMatchClosure_56::<T>::call(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21,
    )
}

#[inline]
pub unsafe fn __invoke_usize_ref<T: Copy>(__args: *mut T, __args_2: usize, __args_3: usize) -> bool
where
    T: CallWithA,
{
    rt::ok!(<T as CallWithA>::call(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __invoke_ref_ref_ref<T: Copy, U: Copy>(__args: *mut T, __args_2: *mut U) -> bool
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
pub unsafe fn __invoke_ref_move_3<T: Copy, _Args1: Copy>(__args: *mut T, __args_2: *mut _Args1)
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
pub unsafe fn __invoke_i32_ref<T: Copy>(__args: *mut T, __args_2: i32, __args_3: i32, __args_4: *mut bool) -> u32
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
    _Args0: CallWith4Inner<T, _Args1, _Args2, _Args3, _Args4, U, V, W, X>,
{
    <_Args0 as CallWith4Inner<T, _Args1, _Args2, _Args3, _Args4, U, V, W, X>>::call(
        ret, __args, __args_2, __args_3, __args_4, __args_5,
    );
}

#[inline]
pub unsafe fn __invoke_11<T: Copy, _Args0: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, U: Copy, V: Copy, W: Copy>(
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
    FindGenericClosure::<*mut *mut T, *mut U>::call_ptr(__args, __args_2)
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
    __args: *mut DestroyClosure<__traits_2<Ok<T>, Err<TemporalError>>>,
    __args_2: *mut __alt<0, Ok<T>>,
) where
    T: Destroy<(), (), (), 0, 0, 0>,
{
    DestroyClosure::<__traits_2<Ok<T>, Err<TemporalError>>>::call_alt(__args, __args_2);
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
    >::call_alt::<N, U>(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_destroy_closure_3<T: Copy, const N: usize, U: Copy>(
    __args: *mut DestroyClosure<T>,
    __args_2: *mut __alt<N, vector<U, allocator<U>>>,
) where
    U: Destroy<(), (), (), 0, 0, 0>,
{
    DestroyClosure::<T>::call_alt_2::<N, U>(__args, __args_2);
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
pub unsafe fn __invoke_14<T: Copy, U: Copy, V: Copy>(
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
pub unsafe fn __invoke_4<_Args0: Copy, T: Copy, U: Copy>(__args: _Args0) -> T
where
    U: backing_store::Call<_Args0, T>,
{
    <U as backing_store::Call<_Args0, T>>::call(__args)
}

#[inline]
pub unsafe fn __invoke_move_4<T: Copy, _Args1: Copy, _Args2: Copy>(__args: *const T, __args_2: _Args1, __args_3: _Args2)
where
    T: CallWithIndex<_Args1, _Args2>,
{
    <T as CallWithIndex<_Args1, _Args2>>::call(__args, __args_2, __args_3);
}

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
pub unsafe fn __invoke_15<_Args0: Copy, T: Copy, U: Copy, V: Copy>(__args: _Args0, __args_2: T, __args_3: T) -> U
where
    V: CallWithMin<_Args0, T, U>,
{
    <V as CallWithMin<_Args0, T, U>>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_ref_ref_ref_2<T: Copy, U: Copy, V: Copy, W: Copy>(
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
    <__perfect_forward_impl<*const CanonicalEquality>>::call_with_2_args::<T, U>(
        __args as *mut __perfect_forward_impl<*const CanonicalEquality>,
        __args_2,
        __args_3,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_equal_to(__args: __equal_to, __args_2: i8, __args_3: i8) -> bool {
    __args.call_i8_i8(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_equal_to_3(__args: __equal_to, __args_2: i32, __args_3: i32) -> bool {
    __args.call_i32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_pair<T: Copy, U: Copy, V: Copy>(__args: __equal_to, __args_2: T, __args_3: T) -> bool
where
    T: EqWithX<U, V>,
{
    __args.call_pair::<T, U, V>(__args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_equal_to_2(__args: __equal_to, __args_2: u8, __args_3: u8) -> bool {
    __args.call_u8_u8(__args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_equal_to_4(__args: __equal_to, __args_2: usize, __args_3: usize) -> bool {
    __args.call_usize(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_equal_to_5<T: Copy>(__args: __equal_to, __args_2: *const T, __args_3: *const T) -> bool
where
    T: EqDebugSideTableEntry,
{
    __args.call::<T>(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_ptr_3<T: Copy>(__args: __equal_to, __args_2: *mut T, __args_3: *mut T) -> bool {
    __args.call_ptr::<T>(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_identity<T: Copy>(__args: __identity, __args_2: T) -> T { __args.call::<T>(__args_2) }

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_i32_void(__args: LessVoid, __args_2: i32, __args_3: i32) -> bool {
    __args.call_i32_i32(__args_2, __args_3)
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

#[inline]
pub unsafe fn __invoke_ptr_ref<T: Copy>(__args: LessVoid, __args_2: *mut T, __args_3: *const T) -> bool {
    __args.call_ptr_2::<T>(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_ptr_2<T: Copy>(__args: LessVoid, __args_2: *mut T, __args_3: *mut T) -> bool {
    __args.call_ptr::<T>(__args_2, __args_3)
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
pub unsafe fn __invoke_impl<T: Copy, U: Copy, _Args2: Copy>(
    __args: *mut ActionIgnoreArgs<ReturnActionImpl<T, U>>,
    __args_2: *mut *mut Isolate,
    __args_3: *mut _Args2,
) -> U {
    ActionIgnoreArgs::<ReturnActionImpl<T, U>>::call::<_Args2>(__args, __args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_body_closure_2<T: Copy, U: Copy>(__args: StdFunctionAdaptor<T>, __args_2: *mut Isolate) -> U
where
    T: gmock_actions::Call<U>,
{
    __args.call::<U>(__args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_test_body_closure<T: Copy, _Args2: Copy, U: Copy>(
    __args: StdFunctionAdaptor<T>,
    __args_2: *mut Isolate,
    __args_3: _Args2,
) -> U
where
    T: CallWithObject<_Args2, U>,
{
    __args.call_2::<_Args2, U>(__args_2, __args_3)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_action_adaptor_2<T: Copy, U: Copy>(
    __args: ActionAdaptor<function_3<*mut T, U>>,
    __args_2: *mut T,
) -> U {
    __args.call(__args_2)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_action_adaptor<T: Copy, U: Copy, _Args2: Copy>(
    __args: ActionAdaptor<function_4<*mut Isolate, T, U>>,
    __args_2: *mut Isolate,
    __args_3: _Args2,
) -> U
where
    OnceAction<function_4<*mut Isolate, T, U>>: gmock_spec_builders::Call<_Args2, U>,
{
    __args.call::<_Args2>(__args_2, __args_3)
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
pub unsafe fn __invoke_u8_ref<T: Copy>(
    __args: *mut FirstLessThan<T>,
    __args_2: *const pair<span<u8, *const u8>, T>,
    __args_3: *mut pair<span<u8, *const u8>, T>,
) -> bool {
    FirstLessThan::<T>::call(__args, __args_2, __args_3)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_u8<T: Copy>(
    __args: *mut FirstLessThan<T>,
    __args_2: *mut pair<span<u8, *const u8>, T>,
    __args_3: *const pair<span<u8, *const u8>, T>,
) -> bool {
    FirstLessThan::<T>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref<T: Copy>(__args: Option<unsafe fn(*mut T)>, __args_2: *mut T) {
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

impl<U: Copy, V: Copy, T: Copy, W: Copy, const N: usize, const M: i32> functional::Invoke<U, V, *mut T, W, N, M>
    for *mut T
where
    T: CallWithSeed<U, V, N, M>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: U) -> V { __invoke_ref_7::<T, U, V, N, M>(__args, __args_2) }
}

impl<T: Copy, T_2: Copy> InvokeRunClosure<T> for *mut T_2
where
    T_2: Call_2,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) { __invoke_3::<T_2>(__args) }
}

impl<U: Copy, T: Copy, T_2: Copy, const N: u16, V: Copy, W: Copy> Invoke<U, T, N, V, W> for *mut T_2
where
    T_2: Call<U, N, V, W>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> U { __invoke_2::<T_2, U, N, V, W>(__args) }
}

impl<_Args1: Copy, _Args2: Copy, T: Copy> InvokeDumpClosure<_Args1, _Args2> for *mut T
where
    T: baseline_compiler::Call<_Args1, _Args2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2) {
        __invoke_ref_5::<T, _Args1, _Args2>(__args, __args_2, __args_3)
    }
}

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

impl<
    U: Copy,
    V: Copy,
    W: Copy,
    T: Copy,
    X: Copy,
    Y: Copy,
    T_2: Copy,
    X_2: Copy,
    Y_2: Copy,
    Z: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    T2: Copy,
> InvokeDerefClosure<U, V, W, T, X, Y, X_2, Y_2, Z, N, M, K, L, N2, N2_2, T2> for *mut T_2
where
    T_2: CallWithOps<U, V, W, X_2, Y_2, Z, N, M, K, L, N2, N2_2, T2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: U, __args_3: V) -> W {
        __invoke_13::<T_2, U, V, W, X_2, Y_2, Z, N, M, K, L, N2, N2_2, T2>(__args, __args_2, __args_3)
    }
}

impl<U: Copy, T: Copy, V: Copy, T_2: Copy, V_2: Copy> InvokeCloneElementsOfFixedArrayClosure<U, T, V, V_2> for *mut T_2
where
    T_2: CallWithArgs<U, V_2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: U) { __invoke_18::<T_2, U, V_2>(__args, __args_2) }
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

#[cfg(feature = "tests")]
rt::forward!(*mut SubstituteArgIdClosure as functional::Invoke<*mut rt::f80, u32, SubstituteArgIdClosure, *mut rt::f80, 0, 0>: __invoke(__args: Self, __args_2: *mut rt::f80) -> u32 = __invoke_rtf80_substitute_arg_id_closure);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> algorithm::InvokeFn<T, U, V, W, X, Y>
    for Option<unsafe fn(T, U) -> V>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: U) -> V {
        __invoke_14::<T, U, V>(__args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy> functional::Invoke<T, bool, *mut Option<unsafe fn(T) -> bool>, U, 0, 0>
    for Option<unsafe fn(T) -> bool>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T) -> bool { __invoke_fn_ref_2::<T>(__args, __args_2) }
}

#[cfg(feature = "v8")]
rt::forward!(*mut rt::MemberFn as InvokeMember<*const CanonicalType, *const CanonicalType>: __invoke(__args: Self, __args_2: *const CanonicalEquality, __args_3: *const CanonicalType, __args_4: *const CanonicalType) -> bool = __invoke_canonical_type);
#[cfg(feature = "v8")]
rt::forward!(*mut rt::MemberFn as InvokeMember<CanonicalValueType, *const CanonicalValueType>: __invoke(__args: Self, __args_2: *const CanonicalEquality, __args_3: CanonicalValueType, __args_4: CanonicalValueType) -> bool = __invoke_canonical_value_type);

impl<_Args1: Copy, _Args2: Copy, T: Copy> InvokeDumpClosure<_Args1, _Args2> for *const T
where
    T: CallWithIndex<_Args1, _Args2>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2) {
        __invoke_move_4::<T, _Args1, _Args2>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "fuzzers")]
rt::forward!(__convert_to_bool<EqualToVoid> as variant::Invoke<i32, *const i32>: __invoke(__args: Self, __args_2: i32, __args_3: i32) -> bool = __invoke_equal_to_i32);
#[cfg(feature = "v8")]
rt::forward!(__convert_to_bool<EqualToVoid> as variant::Invoke<monostate, *const monostate>: __invoke(__args: Self, __args_2: monostate, __args_3: monostate) -> bool = __invoke_monostate);
#[cfg(feature = "fuzzers")]
rt::forward!(__convert_to_bool<EqualToVoid> as InvokeNotEqualTo: __invoke(__args: Self, __args_2: *const string, __args_3: *const string) -> bool = __invoke_equal_to_string);
#[cfg(feature = "v8")]
rt::forward!(__convert_to_bool<EqualToVoid> as variant::Invoke<BinaryOperationHint, *const BinaryOperationHint>: __invoke(__args: Self, __args_2: BinaryOperationHint, __args_3: BinaryOperationHint) -> bool = __invoke_binary_operation_hint);
#[cfg(feature = "v8")]
rt::forward!(__convert_to_bool<EqualToVoid> as variant::Invoke<CompareOperationHint, *const CompareOperationHint>: __invoke(__args: Self, __args_2: CompareOperationHint, __args_3: CompareOperationHint) -> bool = __invoke_compare_operation_hint);
#[cfg(feature = "fuzzers")]
rt::forward!(__convert_to_bool<not_equal_to> as variant::Invoke<i32, *const i32>: __invoke(__args: Self, __args_2: i32, __args_3: i32) -> bool = __invoke_not_equal_to_i32);
#[cfg(feature = "fuzzers")]
rt::forward!(__convert_to_bool<not_equal_to> as InvokeNotEqualTo: __invoke(__args: Self, __args_2: *const string, __args_3: *const string) -> bool = __invoke_not_equal_to_string);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> algorithm::Invoke<i8, T, U> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i8, __args_3: i8) -> bool {
        __invoke_equal_to(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__equal_to as InvokeI32<i8, u8, *const i8, *const u8>: __invoke(__args: Self, __args_2: i8, __args_3: u8) -> bool = __invoke_u8_equal_to);

#[cfg(feature = "v8")]
impl<T: Copy> algorithm::Invoke<i32, T, T> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: i32) -> bool {
        __invoke_equal_to_3(__args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy, V: Copy> InvokeI32<T, T, *const pair<U, V>, *const pair<U, V>> for __equal_to
where
    T: EqWithX<U, V>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: T, __args_3: T) -> bool {
        __invoke_pair::<T, U, V>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__equal_to as InvokeI32<u8, i8, *const u8, *const i8>: __invoke(__args: Self, __args_2: u8, __args_3: i8) -> bool = type_traits::__invoke_i8);

#[cfg(feature = "unittests")]
impl<T: Copy> algorithm::Invoke<u8, T, T> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u8, __args_3: u8) -> bool {
        __invoke_equal_to_2(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> algorithm::Invoke<usize, T, T> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: usize, __args_3: usize) -> bool {
        __invoke_equal_to_4(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__equal_to as algorithm::Invoke<u16, *const u16, *const u16>: __invoke(__args: Self, __args_2: u16, __args_3: u16) -> bool = type_traits::__invoke_u16);
#[cfg(feature = "unittests")]
rt::forward!(__equal_to as InvokeI32<TestClass1, TestClass1, *const TestClass1, *const TestClass1>: __invoke(__args: Self, __args_2: TestClass1, __args_3: TestClass1) -> bool = __invoke_test_class1);
#[cfg(feature = "unittests")]
rt::forward!(__equal_to as InvokeI32<TaggedObject, TaggedObject, *const TaggedObject, *const TaggedObject>: __invoke(__args: Self, __args_2: TaggedObject, __args_3: TaggedObject) -> bool = __invoke_object);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as InvokeI32<OpIndex, OpIndex, *const OpIndex, *const OpIndex>: __invoke(__args: Self, __args_2: OpIndex, __args_3: OpIndex) -> bool = type_traits::__invoke_op_index);
#[cfg(feature = "torque_base")]
rt::forward!(__equal_to as algorithm::Invoke<*const Type, *const *const Type, *const *const Type>: __invoke(__args: Self, __args_2: *const Type, __args_3: *const Type) -> bool = crate::src::torque::copies::lib::type_traits::__invoke_equal_to);

impl<T: Copy> algorithm::InvokeFn<*const T, *const T, bool, *mut __equal_to, *const T, *const T> for __equal_to
where
    T: EqDebugSideTableEntry,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *const T, __args_3: *const T) -> bool {
        __invoke_equal_to_5::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(__equal_to as InvokeI32<ValueType, ValueType, *const ValueType, *const ValueType>: __invoke(__args: Self, __args_2: ValueType, __args_3: ValueType) -> bool = type_traits::__invoke_value_type);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as algorithm::Invoke<f64, *mut f64, *mut f64>: __invoke(__args: Self, __args_2: f64, __args_3: f64) -> bool = type_traits::__invoke_f64);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as algorithm::Invoke<f32, *mut f32, *mut f32>: __invoke(__args: Self, __args_2: f32, __args_3: f32) -> bool = type_traits::__invoke_f32);
#[cfg(feature = "v8")]
rt::forward!(__equal_to as algorithm::Invoke<u32, *mut u32, *mut u32>: __invoke(__args: Self, __args_2: u32, __args_3: u32) -> bool = __invoke_u32_ref);

impl<T: Copy> algorithm::Invoke<*mut T, *const *mut T, *const *mut T> for __equal_to {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut T, __args_3: *mut T) -> bool {
        __invoke_ptr_3::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> InvokeVoidI32<i32, T, *const i32> for LessVoid {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: i32) -> bool {
        __invoke_i32_void(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> InvokeVoidI32<pair<usize, i32>, T, U> for LessVoid {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: pair<usize, i32>, __args_3: pair<usize, i32>) -> bool {
        __invoke_void(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> InvokeVoidI32<u32, T, *const u32> for LessVoid {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: u32, __args_3: u32) -> bool { __invoke_u32(__args, __args_2, __args_3) }
}

#[cfg(feature = "v8")]
rt::forward!(LessVoid as InvokeVoid<usize, usize, *mut LessVoid, *const usize, *const usize>: __invoke(__args: Self, __args_2: usize, __args_3: usize) -> bool = __invoke_usize);
#[cfg(feature = "v8")]
rt::forward!(LessVoid as InvokeVoidI32<SourcePositionTuple, *const SourcePositionTuple, *const SourcePositionTuple>: __invoke(__args: Self, __args_2: SourcePositionTuple, __args_3: SourcePositionTuple) -> bool = __invoke_source_position_tuple);

impl<T: Copy> InvokeVoid<*mut T, *const T, *mut LessVoid, *mut *mut T, *const *const T> for LessVoid {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut T, __args_3: *const T) -> bool {
        __invoke_ptr_ref::<T>(__args, __args_2, __args_3)
    }
}

impl<T: Copy, U: Copy> InvokeVoid<*mut T, *mut T, *mut LessVoid, U, *const *mut T> for LessVoid {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut T, __args_3: *mut T) -> bool {
        __invoke_ptr_2::<T>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(LessVoid as InvokeVoid<UseInterval, UseInterval, *mut LessVoid, *mut UseInterval, *const UseInterval>: __invoke(__args: Self, __args_2: UseInterval, __args_3: UseInterval) -> bool = type_traits::__invoke_use_interval);

impl<T: Copy, U: Copy> Invoke<T, U, 0, (), ()> for Option<unsafe fn() -> T> {
    #[inline(always)]
    unsafe fn __invoke(__args: Self) -> T { __invoke_5::<T>(__args) }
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

impl<_Args1: Copy> functional::Invoke<_Args1, _Args1, *mut identity, _Args1, 0, 0> for identity {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: _Args1) -> _Args1 { __invoke_identity_2::<_Args1>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
rt::forward!(plus<u32> as algorithm::InvokeFn<u32, u32, u32, *mut plus<u32>, u32, u32>: __invoke(__args: Self, __args_2: u32, __args_3: u32) -> u32 = crate::test_::unittests::copies::lib::type_traits::__invoke_u32);
#[cfg(feature = "unittests")]
rt::forward!(plus<u16> as algorithm::InvokeFn<u16, u16, u16, *mut plus<u16>, u16, u16>: __invoke(__args: Self, __args_2: u16, __args_3: u16) -> u16 = crate::test_::unittests::copies::lib::type_traits::__invoke_u16);

impl<T: Copy, U: Copy> InvokeDerefClosure<i32, i32, bool, *mut RangesLess, T, U, (), (), (), 0, 0, 0, 0, 0, 0, ()>
    for RangesLess
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: i32, __args_3: i32) -> bool {
        __invoke_i32_less(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(RangesLess as InvokeDerefClosure<isize, isize, bool, *mut RangesLess, *mut isize, *mut isize, (), (), (), 0, 0, 0, 0, 0, 0, ()>: __invoke(__args: Self, __args_2: isize, __args_3: isize) -> bool = type_traits::__invoke_isize);

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy> functional::Invoke<*mut Isolate, U, *mut StdFunctionAdaptor<T>, *mut Isolate, 0, 0>
    for StdFunctionAdaptor<T>
where
    T: gmock_actions::Call<U>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut Isolate) -> U {
        __invoke_test_body_closure_2::<T, U>(__args, __args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<OnceImpl<i32, usize>> as Invoke<usize, *mut StdFunctionAdaptor<OnceImpl<i32, usize>>, 0, (), ()>: __invoke(__args: Self) -> usize = __invoke_usize_once_impl);

#[cfg(feature = "unittests")]
impl<_Args2: Copy, U: Copy, T: Copy>
    algorithm::InvokeFn<*mut Isolate, _Args2, U, *mut StdFunctionAdaptor<T>, *mut Isolate, _Args2>
    for StdFunctionAdaptor<T>
where
    T: CallWithObject<_Args2, U>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut Isolate, __args_3: _Args2) -> U {
        __invoke_test_body_closure::<T, _Args2, U>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32> as algorithm::InvokeFn<*mut *mut Isolate, *mut Local<SharedArrayBuffer>, Maybe<u32>, *mut StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32>, *mut Isolate, Local<SharedArrayBuffer>>: __invoke(__args: Self, __args_2: *mut *mut Isolate, __args_3: *mut Local<SharedArrayBuffer>) -> Maybe<u32> = __invoke_isolate);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>> as functional::Invoke<*mut *mut Node, Reduction, *mut StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>>, *mut Node, 0, 0>: __invoke(__args: Self, __args_2: *mut *mut Node) -> Reduction = __invoke_node);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure> as InvokeRunClosure<*mut StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure>>: __invoke(__args: Self) = crate::test_::unittests::copies::lib::type_traits::__invoke_test_body_closure);
#[cfg(feature = "unittests")]
rt::forward!(ReturnActionImpl<i32, usize> as Invoke<usize, *mut ReturnActionImpl<i32, usize>, 0, (), ()>: __invoke(__args: Self) -> usize = __invoke_usize_impl);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> functional::Invoke<*mut T, U, *mut ActionAdaptor<function_3<*mut T, U>>, *mut T, 0, 0>
    for ActionAdaptor<function_3<*mut T, U>>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut T) -> U { __invoke_action_adaptor_2::<T, U>(__args, __args_2) }
}

#[cfg(feature = "unittests")]
rt::forward!(ActionAdaptor<function_2<usize>> as Invoke<usize, *mut ActionAdaptor<function_2<usize>>, 0, (), ()>: __invoke(__args: Self) -> usize = crate::test_::unittests::copies::lib::type_traits::__invoke_action_adaptor);

#[cfg(feature = "unittests")]
impl<_Args2: Copy, U: Copy, T: Copy>
    algorithm::InvokeFn<
        *mut Isolate,
        _Args2,
        U,
        *mut ActionAdaptor<function_4<*mut Isolate, T, U>>,
        *mut Isolate,
        _Args2,
    > for ActionAdaptor<function_4<*mut Isolate, T, U>>
where
    OnceAction<function_4<*mut Isolate, T, U>>: gmock_spec_builders::Call<_Args2, U>,
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut Isolate, __args_3: _Args2) -> U {
        __invoke_action_adaptor::<T, U, _Args2>(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ActionAdaptor<function_6> as InvokeRunClosure<*mut ActionAdaptor<function_6>>: __invoke(__args: Self) = crate::test_::unittests::copies::lib::type_traits::__invoke_action_adaptor_2);
#[cfg(feature = "v8")]
rt::forward!(InactiveLiveRangeOrdering as InvokeVoid<*mut LiveRange, *mut LiveRange, *mut InactiveLiveRangeOrdering, *const *mut LiveRange, *mut *mut LiveRange>: __invoke(__args: Self, __args_2: *mut LiveRange, __args_3: *mut LiveRange) -> bool = __invoke_live_range);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> InvokeVoid<*mut LiveRange, *mut LiveRange, *mut LiveRangeOrdering, T, U> for LiveRangeOrdering {
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut LiveRange, __args_3: *mut LiveRange) -> bool {
        __invoke_live_range_ordering(__args, __args_2, __args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(LiveRangeOrdering as InvokeVoid<*mut TopLevelLiveRange, *mut TopLevelLiveRange, *mut LiveRangeOrdering, *mut *mut TopLevelLiveRange, *const *mut TopLevelLiveRange>: __invoke(__args: Self, __args_2: *mut TopLevelLiveRange, __args_3: *mut TopLevelLiveRange) -> bool = __invoke_top_level_live_range);
#[cfg(feature = "v8")]
rt::forward!(EntryPositionLess as algorithm::InvokeFn<*const DebugSideTableEntry, *const DebugSideTableEntry, bool, *mut EntryPositionLess, *const DebugSideTableEntry, *const DebugSideTableEntry>: __invoke(__args: Self, __args_2: *const DebugSideTableEntry, __args_3: *const DebugSideTableEntry) -> bool = __invoke_debug_side_table_entry);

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
        __invoke_12::<T, _Args2, _Args3, _Args4>(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)> as InvokeRegisterRegister<ObjectConversion, Register, Register, *mut ToNumberOrNumeric, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, i32, u8, u8, *mut ToNumberOrNumeric, usize)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ObjectConversion, __args_4: Register, __args_5: Register, __args_6: *mut ToNumberOrNumeric, __args_7: ZoneLabelRef) = __invoke_object_conversion);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize)> as InvokeRegisterRegisterRegister<Register, Register, *mut StoreContextSlotWithWriteBarrier, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: Register, __args_4: Register, __args_5: Register, __args_6: Register, __args_7: *mut StoreContextSlotWithWriteBarrier, __args_8: ZoneLabelRef, __args_9: ZoneLabelRef) = type_traits::__invoke_register_register);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)> as InvokeRegisterRegister<Register, Register, Register, RegisterSnapshot, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: Register, __args_4: Register, __args_5: Register, __args_6: RegisterSnapshot, __args_7: ZoneLabelRef) = __invoke_register_register_snapshot);

#[cfg(feature = "v8")]
impl<_Args2: Copy, _Args5: Copy, V: Copy, T: Copy, U: Copy>
    InvokeRegisterRegister<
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
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)> as InvokeRegister<Register, Register, *mut LoadContextSlot, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: Register, __args_4: Register, __args_5: *mut LoadContextSlot, __args_6: ZoneLabelRef) = type_traits::__invoke_register_zone_label_ref);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)> as InvokeRegisterRegisterRegister<RegisterSnapshot, MapRef, bool, optional<Register>, *mut Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: Register, __args_4: Register, __args_5: RegisterSnapshot, __args_6: MapRef, __args_7: bool, __args_8: ZoneLabelRef, __args_9: optional<Register>) = __invoke_register_map_ref);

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
        __invoke_register::<W, X, *mut V, T, U>(__args, __args_2, __args_3, __args_4, __args_5, __args_6)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)> as InvokeRegister<ZoneLabelRef, Register, Register, RegisterSnapshot, *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: Register, __args_5: Register, __args_6: RegisterSnapshot) = __invoke_register::<usize, u8, RegisterSnapshot, ZoneLabelRef, Register>);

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
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u8, usize)> as tuple::Invoke<Register, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, u8, usize)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: Register, __args_4: ZoneLabelRef) = __invoke_register_maglev_assembler);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    InvokeWithArgs<T, U, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, u8, V, usize)>>
    for Option<unsafe fn(*mut MaglevAssembler, u8, V, usize)>
{
    #[inline(always)]
    unsafe fn __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: T, __args_4: U, __args_5: ZoneLabelRef) {
        __invoke_fn::<u8, V, usize, T, U, ZoneLabelRef>(__args, __args_2, __args_3, __args_4, __args_5)
    }
}

#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)> as InvokeWithArgs<ZoneLabelRef, ZoneLabelRef, Register, *mut Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: ZoneLabelRef, __args_5: Register) = __invoke_fn::<usize, usize, u8, ZoneLabelRef, ZoneLabelRef, Register>);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)> as InvokeBuiltinStringPrototypeCharCodeOrCodePointAtMode<BuiltinStringPrototypeCharCodeOrCodePointAtMode, RegisterSnapshot, ZoneLabelRef, Register, Register, *mut Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: BuiltinStringPrototypeCharCodeOrCodePointAtMode, __args_4: RegisterSnapshot, __args_5: ZoneLabelRef, __args_6: Register, __args_7: Register, __args_8: Register) = __invoke_builtin_string_prototype_char_code_or_code_point_at_mode);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)> as InvokeWithArgs<*mut CheckValueEqualsString, ZoneLabelRef, DeoptimizeReason, *mut Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, u8)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: *mut CheckValueEqualsString, __args_4: ZoneLabelRef, __args_5: DeoptimizeReason) = __invoke_check_value_equals_string);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)> as InvokeRegisterRegister<RegisterSnapshot, Register, Builtin, i32, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: RegisterSnapshot, __args_4: Register, __args_5: Builtin, __args_6: i32, __args_7: ZoneLabelRef) = __invoke_register_snapshot_zone_label_ref_i32);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)> as InvokeRegisterRegister<RegisterSnapshot, Register, Builtin, Register, ZoneLabelRef, *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: RegisterSnapshot, __args_4: Register, __args_5: Builtin, __args_6: Register, __args_7: ZoneLabelRef) = __invoke_register_snapshot_zone_label_ref_register);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)> as InvokeRegisterRegister<RegisterSnapshot, ZoneLabelRef, Register, Register, Register, *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: RegisterSnapshot, __args_4: ZoneLabelRef, __args_5: Register, __args_6: Register, __args_7: Register) = __invoke_register_snapshot_register_zone_label_ref);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)> as InvokeRegisterRegister<RegisterSnapshot, ZoneLabelRef, Register, Register, *mut MigrateMapIfNeeded, *mut Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: RegisterSnapshot, __args_4: ZoneLabelRef, __args_5: Register, __args_6: Register, __args_7: *mut MigrateMapIfNeeded) = __invoke_register_snapshot_migrate_map_if_needed);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)> as InvokeBuiltinStringPrototypeCharCodeOrCodePointAtMode<ZoneLabelRef, Register, i32, RegisterSnapshot, TrustedPointerTag, *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: Register, __args_5: i32, __args_6: Register, __args_7: RegisterSnapshot, __args_8: TrustedPointerTag) = __invoke_zone_label_ref_i32_trusted_pointer_tag);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)> as InvokeBuiltinStringPrototypeCharCodeOrCodePointAtMode<ZoneLabelRef, Register, i32, RegisterSnapshot, ValueIsCompressed, *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, u32)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: Register, __args_5: i32, __args_6: Register, __args_7: RegisterSnapshot, __args_8: ValueIsCompressed) = __invoke_zone_label_ref_i32_value_is_compressed);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)> as InvokeBuiltinStringPrototypeCharCodeOrCodePointAtMode<ZoneLabelRef, Register, Register, RegisterSnapshot, ValueIsCompressed, *mut Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, u32)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: Register, __args_5: Register, __args_6: Register, __args_7: RegisterSnapshot, __args_8: ValueIsCompressed) = __invoke_zone_label_ref_register_register);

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
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)> as InvokeRegister<ZoneLabelRef, *mut CheckedInternalizedString, Register, Register, *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: *mut CheckedInternalizedString, __args_5: Register, __args_6: Register) = __invoke_zone_label_ref_register_checked_internalized_string);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)> as InvokeRegister<ZoneLabelRef, *mut FunctionEntryStackCheck, Builtin, i32, *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: *mut FunctionEntryStackCheck, __args_5: Builtin, __args_6: i32) = __invoke_zone_label_ref_builtin);

#[cfg(feature = "v8")]
impl<T: Copy, _Args6: Copy, U: Copy>
    InvokeRegisterRegister<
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
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, *mut maglev_ir::Node)> as tuple::Invoke<ZoneLabelRef, *mut maglev_ir::Node, *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut maglev_ir::Node)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: *mut maglev_ir::Node) = __invoke_zone_label_ref_fn);
#[cfg(feature = "v8")]
rt::forward!(Option<unsafe fn(*mut MaglevAssembler, usize, *mut maglev_ir::Node, i32)> as InvokeWithArgs<ZoneLabelRef, *mut maglev_ir::Node, ReduceInterruptBudgetType, *mut Option<unsafe fn(*mut MaglevAssembler, usize, *mut maglev_ir::Node, i32)>>: __invoke(__args: Self, __args_2: *mut MaglevAssembler, __args_3: ZoneLabelRef, __args_4: *mut maglev_ir::Node, __args_5: ReduceInterruptBudgetType) = __invoke_zone_label_ref_reduce_interrupt_budget_type);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper<_Ret> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Ret>,
}

#[cfg(feature = "builtins")]
pub type InvokeVoidReturnWrapperJSFunction = __invoke_void_return_wrapper<pair<TNode<JSFunction>, TNode<JSFunction>>>;

impl<_Ret: Copy> __invoke_void_return_wrapper<_Ret> {
    #[inline]
    pub unsafe fn __call_2<T: Copy, U: Copy, V: Copy, _Args1: Copy, const N: i32>(__args: T, __args_2: U) -> _Ret
    where
        T: functional::Invoke<U, _Ret, *mut V, _Args1, 0, N>,
    {
        <T as functional::Invoke<U, _Ret, *mut V, _Args1, 0, N>>::__invoke(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call<T: Copy, U: Copy, V: Copy, W: Copy>(__args: T) -> _Ret
    where
        T: Invoke<_Ret, *mut U, 0, V, W>,
    {
        <T as Invoke<_Ret, *mut U, 0, V, W>>::__invoke(__args)
    }

    #[inline]
    pub unsafe fn __call_ref<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy>(
        __args: *mut T,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: _Args3,
    ) -> _Ret
    where
        T: CallWithStream<_Args1, _Args2, _Args3, _Ret>,
    {
        __invoke_8::<T, _Args1, _Args2, _Args3, _Ret>(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_4<T: Copy, _Args1: Copy, _Args2: Copy>(
        __args: *mut T,
        __args_2: _Args1,
        __args_3: _Args2,
    ) -> _Ret
    where
        T: CallWithContext<_Args1, _Args2, _Ret>,
    {
        __invoke_ref_4::<T, _Args1, _Args2, _Ret>(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_3<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy>(
        __args: *mut T,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: _Args3,
        __args_5: _Args4,
    ) -> _Ret
    where
        T: CallWithSmiValue<_Args1, _Args2, _Args3, _Args4, _Ret, 0>,
    {
        __invoke_ref_3::<T, _Args1, _Args2, _Args3, _Args4, _Ret, 0>(__args, __args_2, __args_3, __args_4, __args_5)
    }

    #[inline]
    pub unsafe fn __call_move_3<T: Copy, U: Copy, V: Copy, _Args1: Copy, _Args2: Copy>(
        __args: T,
        __args_2: U,
        __args_3: V,
    ) -> _Ret
    where
        T: algorithm::InvokeFn<U, V, _Ret, *mut T, _Args1, _Args2>,
    {
        <T as algorithm::InvokeFn<U, V, _Ret, *mut T, _Args1, _Args2>>::__invoke(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __call_move<T: Copy, _Args1: Copy>(ret: *mut _Ret, __args: *mut T, __args_2: _Args1)
    where
        T: CallWithValue<_Ret, _Args1>,
    {
        __invoke_ref_move::<_Ret, T, _Args1>(ret, __args, __args_2);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_isolate<T: Copy, _Args2: Copy>(
        __args: *mut ActionIgnoreArgs<ReturnActionImpl<T, _Ret>>,
        __args_2: *mut *mut Isolate,
        __args_3: *mut _Args2,
    ) -> _Ret {
        __invoke_impl::<T, _Ret, _Args2>(__args, __args_2, __args_3)
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_move_2<T: Copy, _Args1: Copy, U: Copy, V: Copy, W: Copy>(__args: T, __args_2: _Args1) -> _Ret
    where
        _Ret: New<U, V>,
        T: functional::Invoke<_Args1, U, *mut W, _Args1, 0, 0>,
    {
        <_Ret as New<U, V>>::new(<T as functional::Invoke<_Args1, U, *mut W, _Args1, 0, 0>>::__invoke(__args, __args_2))
    }
}

impl __invoke_void_return_wrapper<i32> {
    #[inline]
    pub unsafe fn __call_i32_ref<T: Copy>(__args: *mut T, __args_2: i32, __args_3: i32, __args_4: *mut bool) -> i32
    where
        T: CallWithLhs,
    {
        __invoke_i32_ref::<T>(__args, __args_2, __args_3, __args_4) as i32
    }
}

impl __invoke_void_return_wrapper<isize> {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn __call_test_fast_api_calls_string_closure<T: Copy>(__args: *mut T) -> isize
    where
        T: Call<i32, 0, (), ()>,
    {
        __invoke_2::<T, i32, 0, (), ()>(__args) as isize
    }

    #[inline]
    pub unsafe fn __call_isize_ref<T: Copy>(
        __args: *mut T,
        __args_2: isize,
        __args_3: isize,
        __args_4: *mut bool,
    ) -> isize
    where
        T: CallWithLhsUsize,
    {
        __invoke_isize::<T>(__args, __args_2, __args_3, __args_4) as isize
    }
}

impl<T: Copy> __invoke_void_return_wrapper<vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn __call_ref_2<U: Copy>(ret: *mut vector<T, allocator<T>>, __args: *mut U)
    where
        U: Call_3<vector<T, allocator<T>>>,
    {
        __invoke_ref::<vector<T, allocator<T>>, U>(ret, __args);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __invoke_void_return_wrapper<usize> {
    #[inline]
    pub unsafe fn __call_test_fast_api_calls_string_closure<T: Copy>(__args: *mut T) -> usize
    where
        T: Call<i32, 0, (), ()>,
    {
        __invoke_2::<T, i32, 0, (), ()>(__args) as usize
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<TNode<HeapObject>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_ref_3<T: Copy>(__args: *mut T) -> TNode<HeapObject>
    where
        T: Call<CodeAssemblerCheckedNode<Object, true>, 0, (), ()>,
    {
        <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut __invoke_2::<
            T,
            CodeAssemblerCheckedNode<Object, true>,
            0,
            (),
            (),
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
        T: CallWithContext<TNode<Context>, TNode<HeapObject>, CodeAssemblerCheckedNode<Object, true>>,
    {
        <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut __invoke_ref_4::<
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
    pub unsafe fn __call_ref_2<U: Copy, V: Copy>(__args: *mut U) -> TNode<T>
    where
        TNode<T>: New<TNode<V>, V>,
        U: Call<TNode<V>, 0, (), ()>,
    {
        <TNode<T> as New<TNode<V>, V>>::new(__invoke_2::<U, TNode<V>, 0, (), ()>(__args))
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
        <TNode<Object> as New<TNode<U>, U>>::new(__invoke_8::<
            T,
            TNode<Smi>,
            TNode<Smi>,
            *mut TypedCodeAssemblerVariable<Smi>,
            TNode<U>,
        >(__args, __args_2, __args_3, __args_4))
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<TNode<JSAny>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_ref_3<T: Copy>(__args: *mut T) -> TNode<JSAny>
    where
        T: Call<CodeAssemblerCheckedNode<Object, true>, 0, (), ()>,
    {
        <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut __invoke_2::<
            T,
            CodeAssemblerCheckedNode<Object, true>,
            0,
            (),
            (),
        >(__args))
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl __invoke_void_return_wrapper<TNode<Number>> {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_ref_3<T: Copy>(__args: *mut T) -> TNode<Number>
    where
        T: Call<CodeAssemblerCheckedNode<Object, true>, 0, (), ()>,
    {
        <CodeAssemblerCheckedNode<Object, true>>::to_number_t_node(&mut __invoke_2::<
            T,
            CodeAssemblerCheckedNode<Object, true>,
            0,
            (),
            (),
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
    ) -> TNode<Number> {
        TNode::<Number>::from_t_node_smi(__invoke_ref_3::<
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

pub trait Invoke<T, _Args0, const N: u16, U, V>: Sized {
    unsafe fn __invoke(__args: Self) -> T;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokeVoidReturnWrapperVoid {
    pub _empty: u8,
}

impl InvokeVoidReturnWrapperVoid {
    #[inline]
    pub unsafe fn __call_void_2<T: Copy, U: Copy>(__args: T)
    where
        T: InvokeRunClosure<*mut U>,
    {
        <T as InvokeRunClosure<*mut U>>::__invoke(__args);
    }

    #[inline]
    pub unsafe fn __call_ref<T: Copy, _Args1: Copy, _Args2: Copy>(__args: *mut T, __args_2: _Args1, __args_3: _Args2)
    where
        T: baseline_compiler::Call<_Args1, _Args2>,
    {
        __invoke_ref_5::<T, _Args1, _Args2>(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call<T: Copy, U: Copy, V: Copy, _Args1: Copy, W: Copy>(__args: T, __args_2: U)
    where
        T: InvokeCloneElementsOfFixedArrayClosure<U, *mut V, _Args1, W>,
    {
        <T as InvokeCloneElementsOfFixedArrayClosure<U, *mut V, _Args1, W>>::__invoke(__args, __args_2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __call_move<T: Copy, _Args1: Copy, U: Copy, V: Copy>(__args: *mut T, __args_2: _Args1)
    where
        T: CallWithRet<U>,
        U: New<_Args1, V>,
    {
        __invoke_ref_move_2::<T, _Args1, U, V>(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_void<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, U: Copy>(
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
    pub unsafe fn __call_true<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy>(
        __args: *mut T,
        __args_2: _Args1,
        __args_3: _Args2,
        __args_4: _Args3,
    ) where
        T: js_weak_refs::Call<_Args1, _Args2, _Args3>,
    {
        __invoke_9::<T, _Args1, _Args2, _Args3>(__args, __args_2, __args_3, __args_4);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn __call_name<T: Copy>(__args: *mut T, __args_2: TNode<Name>, __args_3: *mut function_2<TNode<Object>>)
    where
        T: CallWithKey,
    {
        __invoke_fn_function::<T>(__args, __args_2, __args_3);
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
        __invoke_js_any_not_smi_ref::<T, U>(
            __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
        );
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
        T: CallWithMode,
    {
        __invoke_string::<T>(__args, __args_2, __args_3, __args_4);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __call_move_2<T: Copy, _Args1: Copy>(__args: *mut T, __args_2: *mut _Args1)
    where
        _Args1: rt::Destroy + NewWithZone<*mut _Args1, (), false, (), (), false>,
        T: CallWithCompiledWasmModule<_Args1>,
    {
        __invoke_ref_move_3::<T, _Args1>(__args, __args_2);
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
}

pub trait InvokeRunClosure<_Args0>: Sized {
    unsafe fn __invoke(__args: Self);
}

pub trait InvokeCloneElementsOfFixedArrayClosure<T, _Args0, _Args1, U>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: T);
}

pub trait InvokeFn<_Args1, _Args2, _Args3, _Args4, _Args0>: Sized {
    unsafe fn __invoke(__args: Self, __args_2: _Args1, __args_3: _Args2, __args_4: _Args3, __args_5: _Args4);
}

#[inline]
pub unsafe fn __invoke_r_2<T: Copy, U: Copy, _Ret: Copy, V: Copy, _Args1: Copy, const N: i32>(
    __args: T,
    __args_2: U,
) -> _Ret
where
    T: functional::Invoke<U, _Ret, *mut V, _Args1, 0, N>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_2::<T, U, V, _Args1, N>(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r<T: Copy, _Ret: Copy, U: Copy, V: Copy, W: Copy>(__args: T) -> _Ret
where
    T: Invoke<_Ret, *mut U, 0, V, W>,
{
    __invoke_void_return_wrapper::<_Ret>::__call::<T, U, V, W>(__args)
}

#[inline]
pub unsafe fn __invoke_r_ref<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, _Ret: Copy>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
) -> _Ret
where
    T: CallWithStream<_Args1, _Args2, _Args3, _Ret>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_ref::<T, _Args1, _Args2, _Args3>(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_6<T: Copy, _Args1: Copy, _Args2: Copy, _Ret: Copy>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
) -> _Ret
where
    T: CallWithContext<_Args1, _Args2, _Ret>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_4::<T, _Args1, _Args2>(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_5<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, _Ret: Copy>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) -> _Ret
where
    T: CallWithSmiValue<_Args1, _Args2, _Args3, _Args4, _Ret, 0>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_3::<T, _Args1, _Args2, _Args3, _Args4>(
        __args, __args_2, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __invoke_r_i32<T: Copy>(__args: *mut T, __args_2: i32, __args_3: i32, __args_4: *mut bool) -> i32
where
    T: CallWithLhs,
{
    __invoke_void_return_wrapper::<i32>::__call_i32_ref::<T>(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_move<T: Copy, U: Copy, V: Copy, _Ret: Copy, _Args1: Copy, _Args2: Copy>(
    __args: T,
    __args_2: U,
    __args_3: V,
) -> _Ret
where
    T: algorithm::InvokeFn<U, V, _Ret, *mut T, _Args1, _Args2>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_move_3::<T, U, V, _Args1, _Args2>(__args, __args_2, __args_3)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __invoke_r_test_fast_api_calls_string_closure_isize<T: Copy>(__args: *mut T) -> isize
where
    T: Call<i32, 0, (), ()>,
{
    __invoke_void_return_wrapper::<isize>::__call_test_fast_api_calls_string_closure::<T>(__args)
}

#[inline]
pub unsafe fn __invoke_r_isize<T: Copy>(__args: *mut T, __args_2: isize, __args_3: isize, __args_4: *mut bool) -> isize
where
    T: CallWithLhsUsize,
{
    __invoke_void_return_wrapper::<isize>::__call_isize_ref::<T>(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_4<_Ret: Copy, T: Copy, _Args1: Copy>(ret: *mut _Ret, __args: *mut T, __args_2: _Args1)
where
    T: CallWithValue<_Ret, _Args1>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_move::<T, _Args1>(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_ref_vector<T: Copy, U: Copy>(ret: *mut vector<T, allocator<T>>, __args: *mut U)
where
    U: Call_3<vector<T, allocator<T>>>,
{
    __invoke_void_return_wrapper::<vector<T, allocator<T>>>::__call_ref_2::<U>(ret, __args);
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn __invoke_r_test_fast_api_calls_string_closure_usize<T: Copy>(__args: *mut T) -> usize
where
    T: Call<i32, 0, (), ()>,
{
    __invoke_void_return_wrapper::<usize>::__call_test_fast_api_calls_string_closure::<T>(__args)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_r_isolate<T: Copy, _Ret: Copy, _Args2: Copy>(
    __args: *mut ActionIgnoreArgs<ReturnActionImpl<T, _Ret>>,
    __args_2: *mut *mut Isolate,
    __args_3: *mut _Args2,
) -> _Ret {
    __invoke_void_return_wrapper::<_Ret>::__call_isolate::<T, _Args2>(__args, __args_2, __args_3)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_3<T: Copy, _Args1: Copy, _Ret: Copy, U: Copy, V: Copy, W: Copy>(
    __args: T,
    __args_2: _Args1,
) -> _Ret
where
    _Ret: New<U, V>,
    T: functional::Invoke<_Args1, U, *mut W, _Args1, 0, 0>,
{
    __invoke_void_return_wrapper::<_Ret>::__call_move_2::<T, _Args1, U, V, W>(__args, __args_2)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_ref_heap_object<T: Copy>(__args: *mut T) -> TNode<HeapObject>
where
    T: Call<CodeAssemblerCheckedNode<Object, true>, 0, (), ()>,
{
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__call_ref_3::<T>(__args)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_r_ref_t_node<T: Copy, U: Copy, V: Copy>(__args: *mut T) -> TNode<U>
where
    TNode<U>: New<TNode<V>, V>,
    T: Call<TNode<V>, 0, (), ()>,
{
    __invoke_void_return_wrapper::<TNode<U>>::__call_ref_2::<T, V>(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_context<T: Copy>(
    __args: *mut T,
    __args_2: TNode<Context>,
    __args_3: TNode<HeapObject>,
) -> TNode<HeapObject>
where
    T: CallWithContext<TNode<Context>, TNode<HeapObject>, CodeAssemblerCheckedNode<Object, true>>,
{
    __invoke_void_return_wrapper::<TNode<HeapObject>>::__call_context::<T>(__args, __args_2, __args_3)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_smi_object<T: Copy, U: Copy>(
    __args: *mut T,
    __args_2: TNode<Smi>,
    __args_3: TNode<Smi>,
    __args_4: *mut TypedCodeAssemblerVariable<Smi>,
) -> TNode<Object>
where
    TNode<Object>: New<TNode<U>, U>,
    T: CallWithStream<TNode<Smi>, TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, TNode<U>>,
{
    __invoke_void_return_wrapper::<TNode<Object>>::__call_smi::<T, U>(__args, __args_2, __args_3, __args_4)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_ref_js_any<T: Copy>(__args: *mut T) -> TNode<JSAny>
where
    T: Call<CodeAssemblerCheckedNode<Object, true>, 0, (), ()>,
{
    __invoke_void_return_wrapper::<TNode<JSAny>>::__call_ref_3::<T>(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_ref_number<T: Copy>(__args: *mut T) -> TNode<Number>
where
    T: Call<CodeAssemblerCheckedNode<Object, true>, 0, (), ()>,
{
    __invoke_void_return_wrapper::<TNode<Number>>::__call_ref_3::<T>(__args)
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_smi_number<const N: u8, const M: i32>(
    __args: *mut UnaryOpAssemblerImplIncrementOrDecrementClosure<N>,
    __args_2: TNode<Smi>,
    __args_3: *mut TypedCodeAssemblerVariable<Smi>,
    __args_4: *mut CodeAssemblerLabel,
    __args_5: *mut TypedCodeAssemblerVariable<Float64T>,
) -> TNode<Number> {
    __invoke_void_return_wrapper::<TNode<Number>>::__call_smi::<N, M>(__args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __invoke_r_ref_void_2<T: Copy, U: Copy>(__args: T)
where
    T: InvokeRunClosure<*mut U>,
{
    InvokeVoidReturnWrapperVoid::__call_void_2::<T, U>(__args);
}

#[inline]
pub unsafe fn __invoke_r_void_5<T: Copy, _Args1: Copy, _Args2: Copy>(__args: *mut T, __args_2: _Args1, __args_3: _Args2)
where
    T: baseline_compiler::Call<_Args1, _Args2>,
{
    InvokeVoidReturnWrapperVoid::__call_ref::<T, _Args1, _Args2>(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void<T: Copy, U: Copy, V: Copy, _Args1: Copy, W: Copy>(__args: T, __args_2: U)
where
    T: InvokeCloneElementsOfFixedArrayClosure<U, *mut V, _Args1, W>,
{
    InvokeVoidReturnWrapperVoid::__call::<T, U, V, _Args1, W>(__args, __args_2);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_r_void_3<T: Copy, _Args1: Copy, U: Copy, V: Copy>(__args: *mut T, __args_2: _Args1)
where
    T: CallWithRet<U>,
    U: New<_Args1, V>,
{
    InvokeVoidReturnWrapperVoid::__call_move::<T, _Args1, U, V>(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_4<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy, _Args4: Copy, U: Copy>(
    __args: T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
    __args_5: _Args4,
) where
    T: InvokeFn<_Args1, _Args2, _Args3, _Args4, *mut U>,
{
    InvokeVoidReturnWrapperVoid::__call_void::<T, _Args1, _Args2, _Args3, _Args4, U>(
        __args, __args_2, __args_3, __args_4, __args_5,
    );
}

#[inline]
pub unsafe fn __invoke_r_ref_void<T: Copy, _Args1: Copy, _Args2: Copy, _Args3: Copy>(
    __args: *mut T,
    __args_2: _Args1,
    __args_3: _Args2,
    __args_4: _Args3,
) where
    T: js_weak_refs::Call<_Args1, _Args2, _Args3>,
{
    InvokeVoidReturnWrapperVoid::__call_true::<T, _Args1, _Args2, _Args3>(__args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "builtins")]
#[inline]
pub unsafe fn __invoke_r_name<T: Copy>(__args: *mut T, __args_2: TNode<Name>, __args_3: *mut function_2<TNode<Object>>)
where
    T: CallWithKey,
{
    InvokeVoidReturnWrapperVoid::__call_name::<T>(__args, __args_2, __args_3);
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
    InvokeVoidReturnWrapperVoid::__call_js_any_not_smi_ref::<T, U>(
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
    InvokeVoidReturnWrapperVoid::__call_js_any_not_smi_has_property_closure::<T, U>(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __invoke_r_variable_mode<T: Copy>(
    __args: *mut T,
    __args_2: VariableMode,
    __args_3: Handle<String>,
    __args_4: Handle<Object>,
) where
    T: CallWithMode,
{
    InvokeVoidReturnWrapperVoid::__call_variable_mode::<T>(__args, __args_2, __args_3, __args_4);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_r_void_2<T: Copy, _Args1: Copy>(__args: *mut T, __args_2: *mut _Args1)
where
    _Args1: rt::Destroy + NewWithZone<*mut _Args1, (), false, (), (), false>,
    T: CallWithCompiledWasmModule<_Args1>,
{
    InvokeVoidReturnWrapperVoid::__call_move_2::<T, _Args1>(__args, __args_2);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __invoke_r_native_module<T: Copy, U: Copy>(__args: *mut T, __args_2: U)
where
    T: CallWithModule,
    shared_ptr<NativeModule>: NewWithZone<U, (), false, (), (), false>,
{
    InvokeVoidReturnWrapperVoid::__call_native_module::<T, U>(__args, __args_2);
}

#[cfg(feature = "unittests")]
rt::forward!(*mut CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure as InvokeR<i32, isize, f32, f64, f64, 0>: __invoke_r(__args: Self, __args_2: i32, __args_3: isize, __args_4: f32, __args_5: f64) -> f64 = __invoke_r_5::<CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure, i32, isize, f32, f64, f64>);
#[cfg(feature = "builtins")]
rt::forward!(*mut UnaryOpAssemblerImplNegateClosure as InvokeR<TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, *mut CodeAssemblerLabel, *mut TypedCodeAssemblerVariable<Float64T>, TNode<Number>, 0>: __invoke_r(__args: Self, __args_2: TNode<Smi>, __args_3: *mut TypedCodeAssemblerVariable<Smi>, __args_4: *mut CodeAssemblerLabel, __args_5: *mut TypedCodeAssemblerVariable<Float64T>) -> TNode<Number> = __invoke_r_5::<UnaryOpAssemblerImplNegateClosure, TNode<Smi>, *mut TypedCodeAssemblerVariable<Smi>, *mut CodeAssemblerLabel, *mut TypedCodeAssemblerVariable<Float64T>, TNode<Number>>);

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
        __invoke_r_smi_number::<N, M>(__args, __args_2, __args_3, __args_4, __args_5)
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
) -> __map_value_compare<_ArgumentType, pair<_ArgumentType, T>, functional::LessVoid> {
    __map_value_compare::new()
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __type_list_3<_Types0, _Types1, _Types2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Types0, _Types1, _Types2)>,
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
