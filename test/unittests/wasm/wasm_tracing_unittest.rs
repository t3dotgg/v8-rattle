// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-tracing-unittest.cc

use crate::lib::memory::{
    UniquePtrI8ArrayConst, UniquePtrWasmTracingTestTestTracingGlobalRefValueDiffTest,
    UniquePtrWasmTracingTestTestTracingGlobalValueDiffTest, UniquePtrWasmTracingTestTestTracingManyMismatchesTest,
    UniquePtrWasmTracingTestTestTracingMemoryAddressDiffTest, UniquePtrWasmTracingTestTestTracingMemoryValueDiffTest,
    UniquePtrWasmTracingTestTestTracingNoDiffTest, allocator, make_unique,
};
use crate::lib::optional::OptionalCppGCManagedPtr;
use crate::lib::ostream::basic_ostream;
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorGlobalTraceEntry, VectorMemoryTraceEntry};
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::check;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector, vector_of_array_ref, vector_of_ref};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::struct_types::{ComputeOffsets, StructTypeBaseBuilderImplStructTypeZone};
use crate::src::wasm::value_type::{NO_SUPER_TYPE, RefTypeKind, ValueKind, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::VOID_CODE;
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject, WasmTrustedInstanceData};
use crate::src::wasm::wasm_opcodes::{
    EXPR_BR, EXPR_BR_IF, EXPR_DROP, EXPR_ELSE, EXPR_END, EXPR_GLOBAL_GET, EXPR_GLOBAL_SET, EXPR_I32_ADD,
    EXPR_I32_CONST, EXPR_I32_EQ, EXPR_I32_GE_U, EXPR_I32_LE_U, EXPR_IF, EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOOP,
    EXPR_STRUCT_NEW, GC_PREFIX,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_tracing::get_wasm_traces_for_testing;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::fuzzer_common;
use crate::test_::common::wasm::fuzzer_common::{compare_and_print_global_traces, compare_and_print_memory_traces};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::{load_store_opcode_of, to_byte};
use crate::test_::common::wasm::wasm_module_runner::{call_wasm_function_for_testing, compile_for_testing};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_tracing_test;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    WithZoneMixinTestWithContext,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, has_substr, make_predicate_formatter_from_matcher_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestResult {
    pub memory_trace: basic_string<i8>,
    pub global_trace: basic_string<i8>,
    pub rerun_with_tracing: bool,
}

impl WasmTracingTestResult {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).global_trace);
        <basic_string<i8>>::destroy(&raw mut (*this).memory_trace);
    }
}

impl rt::Destroy for WasmTracingTestResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmTracingTestResult) { WasmTracingTestResult::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest {
    pub base: WithZoneMixinTestWithContext,
    pub sigs: TestSignatures,
}

impl WasmTracingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithContext::construct(this as *mut WithZoneMixinTestWithContext);
        *(this as *mut *const rt::Table) = &raw const WASM_TRACING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithContext::destroy(this as *mut WithZoneMixinTestWithContext);
    }

    #[inline]
    pub unsafe fn run_tracing_diff_test(
        ret: *mut WasmTracingTestResult,
        this: *mut Self,
        code_a: ConstVector<u8>,
        code_b: ConstVector<u8>,
    ) {
        rt::object!(
            disable_native_module_cache =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_native_module_cache, false)
        );
        <basic_string<i8>>::construct(&raw mut (*ret).memory_trace);
        <basic_string<i8>>::construct(&raw mut (*ret).global_trace);
        (*ret).rerun_with_tracing = false;
        let _result = rt::guard(ret);
        let v8_isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ) as *mut Isolate;
        let _handle_scope = rt::scoped(HandleScope::new(v8_isolate));
        let instance_a =
            Self::compile_and_run(this, TestSignatures::v_v(), code_a, std::ptr::null_mut::<OptionalCppGCManagedPtr>());
        let instance_b =
            Self::compile_and_run(this, TestSignatures::v_v(), code_b, std::ptr::null_mut::<OptionalCppGCManagedPtr>());
        let instance_data_a = WasmInstanceObject::trusted_data(
            instance_a.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(v8_isolate),
        );
        let instance_data_b = WasmInstanceObject::trusted_data(
            instance_b.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(v8_isolate),
        );
        let module_a = WasmTrustedInstanceData::module(instance_data_a.arrow());
        let globals_match = fuzzer_common::globals_match(v8_isolate, module_a, instance_data_a, instance_data_b, false);
        let memories_match =
            fuzzer_common::memories_match(v8_isolate, module_a, instance_data_a, instance_data_b, false);
        if globals_match && memories_match {
            core::mem::forget(_result);
            return;
        }
        (*ret).rerun_with_tracing = true;
        let should_trace_globals = !globals_match;
        let should_trace_memory = !memories_match;
        rt::object!(
            enable_tracing_globals =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).trace_wasm_globals, should_trace_globals)
        );
        rt::object!(
            enable_tracing_memories =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).trace_wasm_memory, should_trace_memory)
        );
        let traces = get_wasm_traces_for_testing();
        (*traces).should_store_trace = true;
        rt::scoped!(OptionalCppGCManagedPtr, native_module = OptionalCppGCManagedPtr::new());
        Self::compile_and_run(this, TestSignatures::v_v(), code_a, &raw mut native_module);
        rt::scoped!(
            VectorMemoryTraceEntry,
            memory_trace_a = VectorMemoryTraceEntry::new_move(&raw mut (*traces).memory_trace)
        );
        rt::scoped!(
            VectorGlobalTraceEntry,
            global_trace_a = VectorGlobalTraceEntry::new_move(&raw mut (*traces).global_trace)
        );
        VectorMemoryTraceEntry::clear(&raw mut (*traces).memory_trace);
        VectorGlobalTraceEntry::clear(&raw mut (*traces).global_trace);
        Self::compile_and_run(this, TestSignatures::v_v(), code_b, std::ptr::null_mut::<OptionalCppGCManagedPtr>());
        rt::scoped!(
            VectorMemoryTraceEntry,
            memory_trace_b = VectorMemoryTraceEntry::new_move(&raw mut (*traces).memory_trace)
        );
        rt::scoped!(
            VectorGlobalTraceEntry,
            global_trace_b = VectorGlobalTraceEntry::new_move(&raw mut (*traces).global_trace)
        );
        VectorMemoryTraceEntry::clear(&raw mut (*traces).memory_trace);
        VectorGlobalTraceEntry::clear(&raw mut (*traces).global_trace);
        if should_trace_memory {
            rt::object!(memory_ss = basic_ostringstream::construct());
            compare_and_print_memory_traces(
                &raw mut memory_trace_a,
                &raw mut memory_trace_b,
                CppGCManagedPtr::<NativeModule>::raw(OptionalCppGCManagedPtr::arrow_mut_2(&raw mut native_module)),
                memory_ss as *mut basic_ostream,
            );
            {
                rt::temp!(t, basic_string<i8>);
                basic_ostringstream::str(t.p(), memory_ss);
                <basic_string<i8>>::assign_move(&raw mut (*ret).memory_trace, t.live());
            }
        }
        if should_trace_globals {
            rt::object!(global_ss = basic_ostringstream::construct());
            compare_and_print_global_traces(
                &raw mut global_trace_a,
                &raw mut global_trace_b,
                CppGCManagedPtr::<NativeModule>::raw(OptionalCppGCManagedPtr::arrow_mut_2(&raw mut native_module)),
                global_ss as *mut basic_ostream,
            );
            {
                rt::temp!(t, basic_string<i8>);
                basic_ostringstream::str(t.p(), global_ss);
                <basic_string<i8>>::assign_move(&raw mut (*ret).global_trace, t.live());
            }
        }
        (*traces).should_store_trace = false;
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn compile_and_run(
        this: *mut Self,
        sig: *const Signature<ValueType>,
        code: ConstVector<u8>,
        native_module: *mut OptionalCppGCManagedPtr,
    ) -> DirectHandle<WasmInstanceObject> {
        rt::object!(
            builder = WasmModuleBuilder::construct(WithZoneMixinTestWithContext::zone(
                this as *mut WithZoneMixinTestWithContext
            ))
        );
        WasmModuleBuilder::add_memory(builder, 1);
        let i32_ = ValueType::primitive_value_kind(ValueKind::I32);
        WasmModuleBuilder::add_global(builder, i32_, true, WasmInitExpr::default_value(i32_));
        let mut type_builder = StructTypeBaseBuilderImplStructTypeZone::new(
            WithZoneMixinTestWithContext::zone(this as *mut WithZoneMixinTestWithContext),
            1,
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        StructTypeBaseBuilderImplStructTypeZone::add_field(&raw mut type_builder, i32_, true, 0);
        let struct_type =
            StructTypeBaseBuilderImplStructTypeZone::build(&raw mut type_builder, ComputeOffsets::ComputeOffsets);
        let struct_type_index = WasmModuleBuilder::add_struct_type(builder, struct_type, false, NO_SUPER_TYPE);
        let struct_ref = ValueType::ref_module_type_index(
            struct_type_index,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            RefTypeKind::Struct,
        );
        WasmModuleBuilder::add_global(builder, struct_ref, true, WasmInitExpr::struct_new_default(struct_type_index));
        let f = WasmModuleBuilder::add_function(builder, sig);
        WasmFunctionBuilder::add_local(f, ValueType::primitive_value_kind(ValueKind::I32));
        WasmModuleBuilder::add_export(
            WasmFunctionBuilder::builder(f),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"main".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            f,
        );
        WasmFunctionBuilder::emit_code_str(f, code.data(), code.size() as u32);
        let mut buffer = ZoneBuffer::new(
            WithZoneMixinTestWithContext::zone(this as *mut WithZoneMixinTestWithContext),
            ZoneBuffer::INITIAL_SIZE,
        );
        WasmModuleBuilder::write_to(builder, &raw mut buffer);
        let v8_isolate =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ) as *mut Isolate;
        rt::object!(thrower = ErrorThrower::construct(v8_isolate, c"CompileAndRun".as_ptr()));
        let module = compile_for_testing(
            v8_isolate,
            thrower,
            vector_of_ref::<ZoneBuffer, Vector<u8>, *mut u8>(&raw mut buffer).to_u8_vector(),
        )
        .to_handle_checked();
        check!(!module.is_null(), c"!module.is_null()");
        if !native_module.is_null() {
            OptionalCppGCManagedPtr::emplace_move(
                native_module,
                &mut rt::scoped(WasmModuleObject::native_module(module.arrow().arrow().arrow())).0,
            );
        }
        let instance = WasmEngine::sync_instantiate(
            get_wasm_engine(),
            v8_isolate,
            thrower,
            module,
            MaybeDirectHandle::<JSReceiver>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .to_handle_checked();
        check!(!instance.is_null(), c"!instance.is_null()");
        call_wasm_function_for_testing(
            v8_isolate,
            instance,
            c"main".as_ptr(),
            ConstVector::<DirectHandle<Object>>::new(),
            std::ptr::null_mut::<UniquePtrI8ArrayConst>(),
        );
        instance
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestVtable {
    pub destroy: unsafe fn(*mut WasmTracingTest),
    pub delete: unsafe fn(*mut WasmTracingTest),
    pub set_up: unsafe fn(*mut WasmTracingTest),
    pub tear_down: unsafe fn(*mut WasmTracingTest),
    pub test_body: unsafe fn(*mut WasmTracingTest),
    pub setup: unsafe fn(*mut WasmTracingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_TRACING_TEST_VTABLE: rt::Const<(rt::VTable<WasmTracingTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTracingTestVtable {
        destroy: WasmTracingTest::destroy,
        delete: |p0| unsafe {
            WasmTracingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingNoDiffTest {
    pub base: WasmTracingTest,
}

impl WasmTracingTestTestTracingNoDiffTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut code: [u8; 37] = [
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_CONST as u8,
            (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_I32_CONST as u8,
            (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_GLOBAL_SET as u8,
            0,
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            load_store_opcode_of(MachineType::Int32(), false) as u8,
            0,
            0,
            EXPR_GLOBAL_GET as u8,
            0,
            EXPR_DROP as u8,
            EXPR_DROP as u8,
            EXPR_END as u8,
        ];
        let mut result = rt::room!(WasmTracingTestResult);
        WasmTracingTest::run_tracing_diff_test(
            &raw mut result,
            this as *mut WasmTracingTest,
            vector_of_array_ref::<u8, 37>(&raw mut code).to_u8_vector(),
            vector_of_array_ref::<u8, 37>(&raw mut code).to_u8_vector(),
        );
        let _result = rt::guard(&raw mut result);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.rerun_with_tracing),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        180,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.rerun_with_tracing".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(<basic_string<i8>>::empty(
                        &raw const result.memory_trace
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        181,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.memory_trace.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(<basic_string<i8>>::empty(
                        &raw const result.global_trace
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        182,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.global_trace.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmTracingTestTestTracingNoDiffTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestTracingNoDiff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            get_type_id_wasm_tracing_test(),
            SuiteApiResolver::<WasmTracingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<WasmTracingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                168,
            ),
            UniquePtrWasmTracingTestTestTracingNoDiffTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmTracingTestTestTracingNoDiffTest>>(TestFactoryImplVtable::<WasmTracingTestTestTracingNoDiffTest>::new_wasm_tracing_test_test_tracing_no_diff_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTracingTestTestTracingNoDiffTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmTracingTest::construct(this as *mut WasmTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_TRACING_TEST_TEST_TRACING_NO_DIFF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmTracingTest::destroy(this as *mut WasmTracingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingNoDiffTestVtable {
    pub destroy: unsafe fn(*mut WasmTracingTestTestTracingNoDiffTest),
    pub delete: unsafe fn(*mut WasmTracingTestTestTracingNoDiffTest),
    pub set_up: unsafe fn(*mut WasmTracingTestTestTracingNoDiffTest),
    pub tear_down: unsafe fn(*mut WasmTracingTestTestTracingNoDiffTest),
    pub test_body: unsafe fn(*mut WasmTracingTestTestTracingNoDiffTest),
    pub setup: unsafe fn(*mut WasmTracingTestTestTracingNoDiffTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_TRACING_TEST_TEST_TRACING_NO_DIFF_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmTracingTestTestTracingNoDiffTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTracingTestTestTracingNoDiffTestVtable {
        destroy: WasmTracingTestTestTracingNoDiffTest::destroy,
        delete: |p0| unsafe {
            WasmTracingTestTestTracingNoDiffTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmTracingTestTestTracingNoDiffTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingMemoryValueDiffTest {
    pub base: WasmTracingTest,
}

impl WasmTracingTestTestTracingMemoryValueDiffTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test with both a store and a load, with the store value differing.
        let mut code_a: [u8; 26] = [
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_CONST as u8,
            (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            load_store_opcode_of(MachineType::Int32(), false) as u8,
            0,
            0,
            EXPR_DROP as u8,
            EXPR_END as u8,
        ];
        let mut code_b: [u8; 26] = [
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_CONST as u8,
            (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            load_store_opcode_of(MachineType::Int32(), false) as u8,
            0,
            0,
            EXPR_DROP as u8,
            EXPR_END as u8,
        ];
        let mut result = rt::room!(WasmTracingTestResult);
        WasmTracingTest::run_tracing_diff_test(
            &raw mut result,
            this as *mut WasmTracingTest,
            vector_of_array_ref::<u8, 26>(&raw mut code_a).to_u8_vector(),
            vector_of_array_ref::<u8, 26>(&raw mut code_b).to_u8_vector(),
        );
        let _result = rt::guard(&raw mut result);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.rerun_with_tracing),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        204,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.rerun_with_tracing".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<32>(t.p(), rt::literal(b"Found 2 mismatches in 2 entries\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.memory_trace".as_ptr(),
                    &raw const result.memory_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<97>(t.p(), rt::literal(b"Reference: liftoff  func     0:0x61   mem 0 i32.store    to   0000000000000000 val:  i32:4 / 0x4\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.memory_trace".as_ptr(),
                    &raw const result.memory_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<97>(t.p(), rt::literal(b"Actual:    liftoff  func     0:0x61   mem 0 i32.store    to   0000000000000000 val:  i32:3 / 0x3\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.memory_trace".as_ptr(),
                    &raw const result.memory_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(<basic_string<i8>>::empty(
                        &raw const result.global_trace
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        215,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.global_trace.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static WASM_TRACING_TEST_TEST_TRACING_MEMORY_VALUE_DIFF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_tracing_test_test_tracing_memory_value_diff_test_test_info() {
    *WASM_TRACING_TEST_TEST_TRACING_MEMORY_VALUE_DIFF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmTracingTestTestTracingMemoryValueDiffTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestTracingMemoryValueDiff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    185,
                );
                t_2.live()
            },
            get_type_id_wasm_tracing_test(),
            SuiteApiResolver::<WasmTracingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                185,
            ),
            SuiteApiResolver::<WasmTracingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                185,
            ),
            UniquePtrWasmTracingTestTestTracingMemoryValueDiffTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmTracingTestTestTracingMemoryValueDiffTest>>(TestFactoryImplVtable::<WasmTracingTestTestTracingMemoryValueDiffTest>::new_wasm_tracing_test_test_tracing_memory_value_diff_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTracingTestTestTracingMemoryValueDiffTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmTracingTest::construct(this as *mut WasmTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_TRACING_TEST_TEST_TRACING_MEMORY_VALUE_DIFF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmTracingTest::destroy(this as *mut WasmTracingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingMemoryValueDiffTestVtable {
    pub destroy: unsafe fn(*mut WasmTracingTestTestTracingMemoryValueDiffTest),
    pub delete: unsafe fn(*mut WasmTracingTestTestTracingMemoryValueDiffTest),
    pub set_up: unsafe fn(*mut WasmTracingTestTestTracingMemoryValueDiffTest),
    pub tear_down: unsafe fn(*mut WasmTracingTestTestTracingMemoryValueDiffTest),
    pub test_body: unsafe fn(*mut WasmTracingTestTestTracingMemoryValueDiffTest),
    pub setup: unsafe fn(*mut WasmTracingTestTestTracingMemoryValueDiffTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_TRACING_TEST_TEST_TRACING_MEMORY_VALUE_DIFF_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmTracingTestTestTracingMemoryValueDiffTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTracingTestTestTracingMemoryValueDiffTestVtable {
        destroy: WasmTracingTestTestTracingMemoryValueDiffTest::destroy,
        delete: |p0| unsafe {
            WasmTracingTestTestTracingMemoryValueDiffTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmTracingTestTestTracingMemoryValueDiffTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingMemoryAddressDiffTest {
    pub base: WasmTracingTest,
}

impl WasmTracingTestTestTracingMemoryAddressDiffTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test with both a store and a load, with the addresses differing.
        let mut code_a: [u8; 26] = [
            EXPR_I32_CONST as u8,
            (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_CONST as u8,
            (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_I32_CONST as u8,
            (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
            load_store_opcode_of(MachineType::Int32(), false) as u8,
            0,
            0,
            EXPR_DROP as u8,
            EXPR_END as u8,
        ];
        let mut code_b: [u8; 26] = [
            EXPR_I32_CONST as u8,
            (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_CONST as u8,
            (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_I32_CONST as u8,
            (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
            load_store_opcode_of(MachineType::Int32(), false) as u8,
            0,
            0,
            EXPR_DROP as u8,
            EXPR_END as u8,
        ];
        let mut result = rt::room!(WasmTracingTestResult);
        WasmTracingTest::run_tracing_diff_test(
            &raw mut result,
            this as *mut WasmTracingTest,
            vector_of_array_ref::<u8, 26>(&raw mut code_a).to_u8_vector(),
            vector_of_array_ref::<u8, 26>(&raw mut code_b).to_u8_vector(),
        );
        let _result = rt::guard(&raw mut result);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.rerun_with_tracing),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        237,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.rerun_with_tracing".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<32>(t.p(), rt::literal(b"Found 2 mismatches in 2 entries\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.memory_trace".as_ptr(),
                    &raw const result.memory_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<97>(t.p(), rt::literal(b"Reference: liftoff  func     0:0x61   mem 0 i32.store    to   0000000000000004 val:  i32:3 / 0x3\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.memory_trace".as_ptr(),
                    &raw const result.memory_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<97>(t.p(), rt::literal(b"Actual:    liftoff  func     0:0x61   mem 0 i32.store    to   0000000000000002 val:  i32:3 / 0x3\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.memory_trace".as_ptr(),
                    &raw const result.memory_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        247,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(<basic_string<i8>>::empty(
                        &raw const result.global_trace
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        248,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.global_trace.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static WASM_TRACING_TEST_TEST_TRACING_MEMORY_ADDRESS_DIFF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_tracing_test_test_tracing_memory_address_diff_test_test_info() {
    *WASM_TRACING_TEST_TEST_TRACING_MEMORY_ADDRESS_DIFF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmTracingTestTestTracingMemoryAddressDiffTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestTracingMemoryAddressDiff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    218,
                );
                t_2.live()
            },
            get_type_id_wasm_tracing_test(),
            SuiteApiResolver::<WasmTracingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                218,
            ),
            SuiteApiResolver::<WasmTracingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                218,
            ),
            UniquePtrWasmTracingTestTestTracingMemoryAddressDiffTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmTracingTestTestTracingMemoryAddressDiffTest>>(TestFactoryImplVtable::<WasmTracingTestTestTracingMemoryAddressDiffTest>::new_wasm_tracing_test_test_tracing_memory_address_diff_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTracingTestTestTracingMemoryAddressDiffTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmTracingTest::construct(this as *mut WasmTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_TRACING_TEST_TEST_TRACING_MEMORY_ADDRESS_DIFF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmTracingTest::destroy(this as *mut WasmTracingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingMemoryAddressDiffTestVtable {
    pub destroy: unsafe fn(*mut WasmTracingTestTestTracingMemoryAddressDiffTest),
    pub delete: unsafe fn(*mut WasmTracingTestTestTracingMemoryAddressDiffTest),
    pub set_up: unsafe fn(*mut WasmTracingTestTestTracingMemoryAddressDiffTest),
    pub tear_down: unsafe fn(*mut WasmTracingTestTestTracingMemoryAddressDiffTest),
    pub test_body: unsafe fn(*mut WasmTracingTestTestTracingMemoryAddressDiffTest),
    pub setup: unsafe fn(*mut WasmTracingTestTestTracingMemoryAddressDiffTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_TRACING_TEST_TEST_TRACING_MEMORY_ADDRESS_DIFF_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmTracingTestTestTracingMemoryAddressDiffTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTracingTestTestTracingMemoryAddressDiffTestVtable {
        destroy: WasmTracingTestTestTracingMemoryAddressDiffTest::destroy,
        delete: |p0| unsafe {
            WasmTracingTestTestTracingMemoryAddressDiffTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmTracingTestTestTracingMemoryAddressDiffTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingGlobalValueDiffTest {
    pub base: WasmTracingTest,
}

impl WasmTracingTestTestTracingGlobalValueDiffTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut code_a: [u8; 12] = [
            EXPR_I32_CONST as u8,
            (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_GLOBAL_SET as u8,
            0,
            EXPR_GLOBAL_GET as u8,
            0,
            EXPR_DROP as u8,
            EXPR_END as u8,
        ];
        let mut code_b: [u8; 12] = [
            EXPR_I32_CONST as u8,
            (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_GLOBAL_SET as u8,
            0,
            EXPR_GLOBAL_GET as u8,
            0,
            EXPR_DROP as u8,
            EXPR_END as u8,
        ];
        let mut result = rt::room!(WasmTracingTestResult);
        WasmTracingTest::run_tracing_diff_test(
            &raw mut result,
            this as *mut WasmTracingTest,
            vector_of_array_ref::<u8, 12>(&raw mut code_a).to_u8_vector(),
            vector_of_array_ref::<u8, 12>(&raw mut code_b).to_u8_vector(),
        );
        let _result = rt::guard(&raw mut result);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.rerun_with_tracing),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        261,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.rerun_with_tracing".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(<basic_string<i8>>::empty(
                        &raw const result.memory_trace
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        262,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.memory_trace.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<32>(t.p(), rt::literal(b"Found 2 mismatches in 2 entries\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.global_trace".as_ptr(),
                    &raw const result.global_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        264,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<62>(
                        t.p(),
                        rt::literal(b"Reference: liftoff  func     0:0x5b   global.set 0 val: i32:8\0"),
                    );
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.global_trace".as_ptr(),
                    &raw const result.global_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        268,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<62>(
                        t.p(),
                        rt::literal(b"Actual:    liftoff  func     0:0x5b   global.set 0 val: i32:7\0"),
                    );
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.global_trace".as_ptr(),
                    &raw const result.global_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_TRACING_TEST_TEST_TRACING_GLOBAL_VALUE_DIFF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_tracing_test_test_tracing_global_value_diff_test_test_info() {
    *WASM_TRACING_TEST_TEST_TRACING_GLOBAL_VALUE_DIFF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmTracingTestTestTracingGlobalValueDiffTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestTracingGlobalValueDiff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    251,
                );
                t_2.live()
            },
            get_type_id_wasm_tracing_test(),
            SuiteApiResolver::<WasmTracingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                251,
            ),
            SuiteApiResolver::<WasmTracingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                251,
            ),
            UniquePtrWasmTracingTestTestTracingGlobalValueDiffTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmTracingTestTestTracingGlobalValueDiffTest>>(TestFactoryImplVtable::<WasmTracingTestTestTracingGlobalValueDiffTest>::new_wasm_tracing_test_test_tracing_global_value_diff_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTracingTestTestTracingGlobalValueDiffTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmTracingTest::construct(this as *mut WasmTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_TRACING_TEST_TEST_TRACING_GLOBAL_VALUE_DIFF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmTracingTest::destroy(this as *mut WasmTracingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingGlobalValueDiffTestVtable {
    pub destroy: unsafe fn(*mut WasmTracingTestTestTracingGlobalValueDiffTest),
    pub delete: unsafe fn(*mut WasmTracingTestTestTracingGlobalValueDiffTest),
    pub set_up: unsafe fn(*mut WasmTracingTestTestTracingGlobalValueDiffTest),
    pub tear_down: unsafe fn(*mut WasmTracingTestTestTracingGlobalValueDiffTest),
    pub test_body: unsafe fn(*mut WasmTracingTestTestTracingGlobalValueDiffTest),
    pub setup: unsafe fn(*mut WasmTracingTestTestTracingGlobalValueDiffTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_TRACING_TEST_TEST_TRACING_GLOBAL_VALUE_DIFF_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmTracingTestTestTracingGlobalValueDiffTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTracingTestTestTracingGlobalValueDiffTestVtable {
        destroy: WasmTracingTestTestTracingGlobalValueDiffTest::destroy,
        delete: |p0| unsafe {
            WasmTracingTestTestTracingGlobalValueDiffTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmTracingTestTestTracingGlobalValueDiffTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingGlobalRefValueDiffTest {
    pub base: WasmTracingTest,
}

impl WasmTracingTestTestTracingGlobalRefValueDiffTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut code_a: [u8; 12] = [
            EXPR_I32_CONST as u8,
            (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW as u8,
            to_byte(0),
            EXPR_GLOBAL_SET as u8,
            1,
            EXPR_END as u8,
        ];
        let mut code_b: [u8; 12] = [
            EXPR_I32_CONST as u8,
            (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
            GC_PREFIX as u8,
            EXPR_STRUCT_NEW as u8,
            to_byte(0),
            EXPR_GLOBAL_SET as u8,
            1,
            EXPR_END as u8,
        ];
        let mut result = rt::room!(WasmTracingTestResult);
        WasmTracingTest::run_tracing_diff_test(
            &raw mut result,
            this as *mut WasmTracingTest,
            vector_of_array_ref::<u8, 12>(&raw mut code_a).to_u8_vector(),
            vector_of_array_ref::<u8, 12>(&raw mut code_b).to_u8_vector(),
        );
        let _result = rt::guard(&raw mut result);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.rerun_with_tracing),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        288,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.rerun_with_tracing".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(<basic_string<i8>>::empty(
                        &raw const result.memory_trace
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        289,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.memory_trace.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<33>(t.p(), rt::literal(b"Traces are identical (1 entries)\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.global_trace".as_ptr(),
                    &raw const result.global_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<54>(t.p(), rt::literal(b"liftoff  func     0:0x5e   global.set 1 val: (ref 32)\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.global_trace".as_ptr(),
                    &raw const result.global_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        294,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_TRACING_TEST_TEST_TRACING_GLOBAL_REF_VALUE_DIFF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_tracing_test_test_tracing_global_ref_value_diff_test_test_info() {
    *WASM_TRACING_TEST_TEST_TRACING_GLOBAL_REF_VALUE_DIFF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmTracingTestTestTracingGlobalRefValueDiffTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestTracingGlobalRefValueDiff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    275,
                );
                t_2.live()
            },
            get_type_id_wasm_tracing_test(),
            SuiteApiResolver::<WasmTracingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                275,
            ),
            SuiteApiResolver::<WasmTracingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                275,
            ),
            UniquePtrWasmTracingTestTestTracingGlobalRefValueDiffTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmTracingTestTestTracingGlobalRefValueDiffTest>>(TestFactoryImplVtable::<WasmTracingTestTestTracingGlobalRefValueDiffTest>::new_wasm_tracing_test_test_tracing_global_ref_value_diff_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTracingTestTestTracingGlobalRefValueDiffTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmTracingTest::construct(this as *mut WasmTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_TRACING_TEST_TEST_TRACING_GLOBAL_REF_VALUE_DIFF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmTracingTest::destroy(this as *mut WasmTracingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingGlobalRefValueDiffTestVtable {
    pub destroy: unsafe fn(*mut WasmTracingTestTestTracingGlobalRefValueDiffTest),
    pub delete: unsafe fn(*mut WasmTracingTestTestTracingGlobalRefValueDiffTest),
    pub set_up: unsafe fn(*mut WasmTracingTestTestTracingGlobalRefValueDiffTest),
    pub tear_down: unsafe fn(*mut WasmTracingTestTestTracingGlobalRefValueDiffTest),
    pub test_body: unsafe fn(*mut WasmTracingTestTestTracingGlobalRefValueDiffTest),
    pub setup: unsafe fn(*mut WasmTracingTestTestTracingGlobalRefValueDiffTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_TRACING_TEST_TEST_TRACING_GLOBAL_REF_VALUE_DIFF_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmTracingTestTestTracingGlobalRefValueDiffTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTracingTestTestTracingGlobalRefValueDiffTestVtable {
        destroy: WasmTracingTestTestTracingGlobalRefValueDiffTest::destroy,
        delete: |p0| unsafe {
            WasmTracingTestTestTracingGlobalRefValueDiffTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmTracingTestTestTracingGlobalRefValueDiffTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingManyMismatchesTest {
    pub base: WasmTracingTest,
}

impl WasmTracingTestTestTracingManyMismatchesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // if i == 100, break
        // if i >= 5 && i <= 40, store 0, if i >= 70, store 1, else store i
        let mut code_a: [u8; 115] = [
            EXPR_LOOP as u8,
            VOID_CODE,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            (100 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((100i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((100i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((100i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((100i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_EQ as u8,
            EXPR_BR_IF as u8,
            1,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            (5 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((5i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((5i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((5i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((5i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_LE_U as u8,
            EXPR_IF as u8,
            VOID_CODE,
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_ELSE as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            (40 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((40i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((40i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((40i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((40i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_LE_U as u8,
            EXPR_IF as u8,
            VOID_CODE,
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_ELSE as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            (70 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((70i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((70i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((70i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((70i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_GE_U as u8,
            EXPR_IF as u8,
            VOID_CODE,
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_CONST as u8,
            (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_ELSE as u8,
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_END as u8,
            EXPR_END as u8,
            EXPR_END as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            1,
            EXPR_I32_ADD as u8,
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_BR as u8,
            0,
            EXPR_END as u8,
            EXPR_END as u8,
        ];
        // if i == 100, break
        // if i >= 5 && i <= 40, store 2, if i >= 70, store 3, else store i
        let mut code_b: [u8; 115] = [
            EXPR_LOOP as u8,
            VOID_CODE,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            (100 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((100i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((100i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((100i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((100i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_EQ as u8,
            EXPR_BR_IF as u8,
            1,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            (5 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((5i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((5i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((5i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((5i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_LE_U as u8,
            EXPR_IF as u8,
            VOID_CODE,
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_ELSE as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            (40 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((40i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((40i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((40i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((40i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_LE_U as u8,
            EXPR_IF as u8,
            VOID_CODE,
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_CONST as u8,
            (2 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_ELSE as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            (70 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((70i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((70i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((70i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((70i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_GE_U as u8,
            EXPR_IF as u8,
            VOID_CODE,
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_CONST as u8,
            (3 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_ELSE as u8,
            EXPR_I32_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_LOCAL_GET as u8,
            0,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_END as u8,
            EXPR_END as u8,
            EXPR_END as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONST as u8,
            1,
            EXPR_I32_ADD as u8,
            EXPR_LOCAL_SET as u8,
            0,
            EXPR_BR as u8,
            0,
            EXPR_END as u8,
            EXPR_END as u8,
        ];
        let mut result = rt::room!(WasmTracingTestResult);
        WasmTracingTest::run_tracing_diff_test(
            &raw mut result,
            this as *mut WasmTracingTest,
            vector_of_array_ref::<u8, 115>(&raw mut code_a).to_u8_vector(),
            vector_of_array_ref::<u8, 115>(&raw mut code_b).to_u8_vector(),
        );
        let _result = rt::guard(&raw mut result);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.rerun_with_tracing),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        349,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.rerun_with_tracing".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(<basic_string<i8>>::empty(
                        &raw const result.global_trace
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.global_trace.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<36>(t.p(), rt::literal(b"Found 65 mismatches in 100 entries.\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.memory_trace".as_ptr(),
                    &raw const result.memory_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        352,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<44>(t.p(), rt::literal(b"Context around the first mismatch at line 7\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.memory_trace".as_ptr(),
                    &raw const result.memory_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        354,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<106>(t.p(), rt::literal(b"Match    at line 6: liftoff  func     0:0x75   mem 0 i32.store    to   0000000000000000 val:  i32:5 / 0x5\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.memory_trace".as_ptr(),
                    &raw const result.memory_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<26>(t.p(), rt::literal(b"[...]\nMismatch at line 71\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.memory_trace".as_ptr(),
                    &raw const result.memory_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, PolymorphicMatcher<HasSubstrMatcher>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>);
                make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<HasSubstrMatcher>>(t_2.p(), {
                    has_substr::<35>(t.p(), rt::literal(b"[... 15 more mismatches not shown]\0"));
                    t.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::call_string::<false>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"result.memory_trace".as_ptr(),
                    &raw const result.memory_trace,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        363,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static WASM_TRACING_TEST_TEST_TRACING_MANY_MISMATCHES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_tracing_test_test_tracing_many_mismatches_test_test_info() {
    *WASM_TRACING_TEST_TEST_TRACING_MANY_MISMATCHES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmTracingTestTestTracingManyMismatchesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestTracingManyMismatches".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    297,
                );
                t_2.live()
            },
            get_type_id_wasm_tracing_test(),
            SuiteApiResolver::<WasmTracingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                297,
            ),
            SuiteApiResolver::<WasmTracingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                297,
            ),
            UniquePtrWasmTracingTestTestTracingManyMismatchesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmTracingTestTestTracingManyMismatchesTest>>(TestFactoryImplVtable::<WasmTracingTestTestTracingManyMismatchesTest>::new_wasm_tracing_test_test_tracing_many_mismatches_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTracingTestTestTracingManyMismatchesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmTracingTest::construct(this as *mut WasmTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_TRACING_TEST_TEST_TRACING_MANY_MISMATCHES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmTracingTest::destroy(this as *mut WasmTracingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingManyMismatchesTestVtable {
    pub destroy: unsafe fn(*mut WasmTracingTestTestTracingManyMismatchesTest),
    pub delete: unsafe fn(*mut WasmTracingTestTestTracingManyMismatchesTest),
    pub set_up: unsafe fn(*mut WasmTracingTestTestTracingManyMismatchesTest),
    pub tear_down: unsafe fn(*mut WasmTracingTestTestTracingManyMismatchesTest),
    pub test_body: unsafe fn(*mut WasmTracingTestTestTracingManyMismatchesTest),
    pub setup: unsafe fn(*mut WasmTracingTestTestTracingManyMismatchesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_TRACING_TEST_TEST_TRACING_MANY_MISMATCHES_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmTracingTestTestTracingManyMismatchesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTracingTestTestTracingManyMismatchesTestVtable {
        destroy: WasmTracingTestTestTracingManyMismatchesTest::destroy,
        delete: |p0| unsafe {
            WasmTracingTestTestTracingManyMismatchesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmTracingTestTestTracingManyMismatchesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
