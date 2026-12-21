// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-tracing-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrWasmTracingTestTestTracingGlobalRefValueDiffTest, UniquePtrWasmTracingTestTestTracingGlobalValueDiffTest,
    UniquePtrWasmTracingTestTestTracingManyMismatchesTest, UniquePtrWasmTracingTestTestTracingMemoryAddressDiffTest,
    UniquePtrWasmTracingTestTestTracingMemoryValueDiffTest, UniquePtrWasmTracingTestTestTracingNoDiffTest, allocator,
    make_unique,
};
use crate::lib::optional::{OptionalMoveBaseCppGCManagedPtr, optional};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{GlobalTrace, MemoryTrace};
use crate::src::base::logging::check;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::{Vector, vector_of, vector_of_2};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::FunctionSig;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::struct_types::{BuilderImpl, ComputeOffsets, StructType};
use crate::src::wasm::value_type::{NO_SUPER_TYPE, RefTypeKind, ValueKind, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::VOID_CODE;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::WasmInstanceObject;
use crate::src::wasm::wasm_opcodes::{
    EXPR_BR, EXPR_BR_IF, EXPR_DROP, EXPR_ELSE, EXPR_END, EXPR_GLOBAL_GET, EXPR_GLOBAL_SET, EXPR_I32_ADD,
    EXPR_I32_CONST, EXPR_I32_EQ, EXPR_I32_GE_U, EXPR_I32_LE_U, EXPR_IF, EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOOP,
    EXPR_STRUCT_NEW, GC_PREFIX,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_tracing::get_wasm_traces_for_testing;
use crate::src::zone::zone::Zone;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::fuzzer_common;
use crate::test_::common::wasm::fuzzer_common::{compare_and_print_global_traces, compare_and_print_memory_traces};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::{load_store_opcode_of, to_byte};
use crate::test_::common::wasm::wasm_module_runner::{call_wasm_function_for_testing, compile_for_testing};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_tracing_test;
use crate::test_::unittests::test_utils::{TestWithContextAndZone, TestWithIsolate};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, has_substr, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestResult {
    pub memory_trace: string,
    pub global_trace: string,
    pub rerun_with_tracing: bool,
}

impl WasmTracingTestResult {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.global_trace.destroy();
        self.memory_trace.destroy();
    }
}

impl rt::Destroy for WasmTracingTestResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmTracingTestResult) { WasmTracingTestResult::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest {
    pub base: TestWithContextAndZone,
    pub sigs: TestSignatures,
}

rt::derives!(WasmTracingTest, base: TestWithContextAndZone);

impl WasmTracingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContextAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_TRACING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContextAndZone::destroy(self); }

    #[inline]
    pub unsafe fn run_tracing_diff_test(
        &self,
        ret: Ptr<WasmTracingTestResult>,
        code_a: Vector<u8>,
        code_b: Vector<u8>,
    ) {
        rt::object!(
            disable_native_module_cache =
                FlagScope::<bool>::construct(V8_FLAGS.p().wasm_native_module_cache.p(), false)
        );
        *ret.m() = WasmTracingTestResult {
            memory_trace: string::new(),
            global_trace: string::new(),
            rerun_with_tracing: false,
        };
        let _result = rt::guard(ret);
        let v8_isolate = TestWithIsolate::isolate(self).cast::<Isolate>();
        let _handle_scope = rt::scoped(HandleScope::new(v8_isolate));
        let instance_a = self.compile_and_run(TestSignatures::v_v(), code_a, Ptr::null());
        let instance_b = self.compile_and_run(TestSignatures::v_v(), code_b, Ptr::null());
        let instance_data_a = instance_a.trusted_data(IsolateForSandbox::from_isolate(v8_isolate));
        let instance_data_b = instance_b.trusted_data(IsolateForSandbox::from_isolate(v8_isolate));
        let module_a = instance_data_a.module();
        let globals_match = fuzzer_common::globals_match(v8_isolate, module_a, instance_data_a, instance_data_b, false);
        let memories_match =
            fuzzer_common::memories_match(v8_isolate, module_a, instance_data_a, instance_data_b, false);
        if globals_match && memories_match {
            core::mem::forget(_result);
            return;
        }
        ret.m().rerun_with_tracing = true;
        let should_trace_globals = !globals_match;
        let should_trace_memory = !memories_match;
        rt::object!(
            enable_tracing_globals =
                FlagScope::<bool>::construct(V8_FLAGS.p().trace_wasm_globals.p(), should_trace_globals)
        );
        rt::object!(
            enable_tracing_memories =
                FlagScope::<bool>::construct(V8_FLAGS.p().trace_wasm_memory.p(), should_trace_memory)
        );
        let traces = get_wasm_traces_for_testing();
        traces.m().should_store_trace = true;
        rt::scoped!(
            optional<CppGCManagedPtr<NativeModule>, OptionalMoveBaseCppGCManagedPtr>,
            native_module = optional::<CppGCManagedPtr<NativeModule>, OptionalMoveBaseCppGCManagedPtr>::new()
        );
        self.compile_and_run(TestSignatures::v_v(), code_a, native_module.p());
        rt::scoped!(MemoryTrace, memory_trace_a = MemoryTrace::new_move(traces.memory_trace.p()));
        rt::scoped!(GlobalTrace, global_trace_a = GlobalTrace::new_move(traces.global_trace.p()));
        traces.memory_trace.clear();
        traces.global_trace.clear();
        self.compile_and_run(TestSignatures::v_v(), code_b, Ptr::null());
        rt::scoped!(MemoryTrace, memory_trace_b = MemoryTrace::new_move(traces.memory_trace.p()));
        rt::scoped!(GlobalTrace, global_trace_b = GlobalTrace::new_move(traces.global_trace.p()));
        traces.memory_trace.clear();
        traces.global_trace.clear();
        if should_trace_memory {
            rt::object!(memory_ss = ostringstream::construct());
            compare_and_print_memory_traces(
                memory_trace_a.p(),
                memory_trace_b.p(),
                (*native_module.arrow_mut_2()).raw(),
                memory_ss.cast(),
            );
            rt::object!(string, t = memory_ss.str());
            ret.memory_trace.assign_move(t);
        }
        if should_trace_globals {
            rt::object!(global_ss = ostringstream::construct());
            compare_and_print_global_traces(
                global_trace_a.p(),
                global_trace_b.p(),
                (*native_module.arrow_mut_2()).raw(),
                global_ss.cast(),
            );
            rt::object!(string, t = global_ss.str());
            ret.global_trace.assign_move(t);
        }
        traces.m().should_store_trace = false;
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn compile_and_run(
        &self,
        sig: Ptr<FunctionSig>,
        code: Vector<u8>,
        native_module: Ptr<optional<CppGCManagedPtr<NativeModule>, OptionalMoveBaseCppGCManagedPtr>>,
    ) -> DirectHandle<WasmInstanceObject> {
        rt::object!(builder = WasmModuleBuilder::construct(self.zone()));
        builder.add_memory(1);
        let i32_ = ValueType::primitive_value_kind(ValueKind::I32);
        builder.add_global(i32_, true, WasmInitExpr::default_value(i32_));
        let type_builder =
            BuilderImpl::<StructType, ValueType, Zone>::new(self.zone(), 1, false, SharedFlag::new(false));
        type_builder.add_field(i32_, true, 0);
        let struct_type = type_builder.build(ComputeOffsets::ComputeOffsets);
        let struct_type_index = builder.add_struct_type(struct_type, false, NO_SUPER_TYPE);
        let struct_ref =
            ValueType::ref_module_type_index(struct_type_index, SharedFlag::new(false), RefTypeKind::Struct);
        builder.add_global(struct_ref, true, WasmInitExpr::struct_new_default(struct_type_index));
        let f = builder.add_function(sig);
        f.add_local(ValueType::primitive_value_kind(ValueKind::I32));
        f.builder().add_export(string_view::of(c"main"), f);
        f.emit_code_str(code.data(), code.size() as u32);
        let mut buffer = ZoneBuffer::new(self.zone(), ZoneBuffer::INITIAL_SIZE);
        builder.write_to(buffer.p());
        let v8_isolate = TestWithIsolate::isolate(self).cast::<Isolate>();
        rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(v8_isolate, c"CompileAndRun".p()));
        let module =
            compile_for_testing(v8_isolate, thrower.p(), vector_of(buffer.p()).to_vector()).to_handle_checked();
        check!(!module.is_null(), c"!module.is_null()");
        if !native_module.is_null() {
            native_module.emplace_with_arg::<CppGCManagedPtr<NativeModule>, CppGCManagedPtr<NativeModule>, ()>(
                Ptr::to(&mut rt::scoped(module.native_module()).0),
            );
        }
        let instance = get_wasm_engine()
            .sync_instantiate(v8_isolate, thrower.p(), module, MaybeDirectHandle::new(), MaybeDirectHandle::new())
            .to_handle_checked();
        check!(!instance.is_null(), c"!instance.is_null()");
        call_wasm_function_for_testing(v8_isolate, instance, c"main".p(), Vector::new(), Ptr::null());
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
    type_info: ptr::null(),
    slots: WasmTracingTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingNoDiffTest {
    pub base: WasmTracingTest,
}

rt::derives!(WasmTracingTestTestTracingNoDiffTest, base: WasmTracingTest);

impl WasmTracingTestTestTracingNoDiffTest {
    pub unsafe fn test_body(&self) {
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
        rt::object!(WasmTracingTestResult, mut result = self.run_tracing_diff_test(vector_of_2(code.p()).to_vector(), vector_of_2(code.p()).to_vector()));
        expect_false!(
            result.rerun_with_tracing,
            c"../../test/unittests/wasm/wasm-tracing-unittest.cc",
            c"result.rerun_with_tracing",
            180
        );
        expect_true!(
            result.memory_trace.empty(),
            c"../../test/unittests/wasm/wasm-tracing-unittest.cc",
            c"result.memory_trace.empty()",
            181
        );
        expect_true_2!(
            result.global_trace.empty(),
            c"../../test/unittests/wasm/wasm-tracing-unittest.cc",
            c"result.global_trace.empty()",
            182
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmTracingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestTracingNoDiff".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 168)).0), get_type_id_wasm_tracing_test(), SuiteApiResolver::<WasmTracingTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), 168), SuiteApiResolver::<WasmTracingTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), 168), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmTracingTestTestTracingNoDiffTest>(TestFactoryImpl::<WasmTracingTestTestTracingNoDiffTest>::new_wasm_tracing_test_test_tracing_no_diff_test())).0).release().cast())
    };
}

impl WasmTracingTestTestTracingNoDiffTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmTracingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_TRACING_TEST_TEST_TRACING_NO_DIFF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmTracingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmTracingTestTestTracingNoDiffTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingMemoryValueDiffTest {
    pub base: WasmTracingTest,
}

rt::derives!(WasmTracingTestTestTracingMemoryValueDiffTest, base: WasmTracingTest);

impl WasmTracingTestTestTracingMemoryValueDiffTest {
    pub unsafe fn test_body(&self) {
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
        rt::object!(WasmTracingTestResult, mut result = self.run_tracing_diff_test(vector_of_2(code_a.p()).to_vector(), vector_of_2(code_b.p()).to_vector()));
        expect_true!(
            result.rerun_with_tracing,
            c"../../test/unittests/wasm/wasm-tracing-unittest.cc",
            c"result.rerun_with_tracing",
            204
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    PolymorphicMatcher<HasSubstrMatcher>,
                    t = has_substr::<32>(Ptr::new(rt::literal(b"Found 2 mismatches in 2 entries\0")))
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"result.memory_trace".p(), result.memory_trace.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                        206,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t = has_substr::<97>(Ptr::new(rt::literal(b"Reference: liftoff  func     0:0x61   mem 0 i32.store    to   0000000000000000 val:  i32:4 / 0x4\0"))));
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"result.memory_trace".p(), result.memory_trace.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                        210,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t = has_substr::<97>(Ptr::new(rt::literal(b"Actual:    liftoff  func     0:0x61   mem 0 i32.store    to   0000000000000000 val:  i32:3 / 0x3\0"))));
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"result.memory_trace".p(), result.memory_trace.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                        214,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true_2!(
            result.global_trace.empty(),
            c"../../test/unittests/wasm/wasm-tracing-unittest.cc",
            c"result.global_trace.empty()",
            215
        );
    }
}

pub static WASM_TRACING_TEST_TEST_TRACING_MEMORY_VALUE_DIFF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_tracing_test_test_tracing_memory_value_diff_test_test_info() {
    *WASM_TRACING_TEST_TEST_TRACING_MEMORY_VALUE_DIFF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmTracingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestTracingMemoryValueDiff".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 185)).0), get_type_id_wasm_tracing_test(), SuiteApiResolver::<WasmTracingTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), 185), SuiteApiResolver::<WasmTracingTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), 185), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmTracingTestTestTracingMemoryValueDiffTest>(TestFactoryImpl::<WasmTracingTestTestTracingMemoryValueDiffTest>::new_wasm_tracing_test_test_tracing_memory_value_diff_test())).0).release().cast())
    };
}

impl WasmTracingTestTestTracingMemoryValueDiffTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmTracingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_TRACING_TEST_TEST_TRACING_MEMORY_VALUE_DIFF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmTracingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmTracingTestTestTracingMemoryValueDiffTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingMemoryAddressDiffTest {
    pub base: WasmTracingTest,
}

rt::derives!(WasmTracingTestTestTracingMemoryAddressDiffTest, base: WasmTracingTest);

impl WasmTracingTestTestTracingMemoryAddressDiffTest {
    pub unsafe fn test_body(&self) {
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
        rt::object!(WasmTracingTestResult, mut result = self.run_tracing_diff_test(vector_of_2(code_a.p()).to_vector(), vector_of_2(code_b.p()).to_vector()));
        expect_true!(
            result.rerun_with_tracing,
            c"../../test/unittests/wasm/wasm-tracing-unittest.cc",
            c"result.rerun_with_tracing",
            237
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    PolymorphicMatcher<HasSubstrMatcher>,
                    t = has_substr::<32>(Ptr::new(rt::literal(b"Found 2 mismatches in 2 entries\0")))
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"result.memory_trace".p(), result.memory_trace.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                        239,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t = has_substr::<97>(Ptr::new(rt::literal(b"Reference: liftoff  func     0:0x61   mem 0 i32.store    to   0000000000000004 val:  i32:3 / 0x3\0"))));
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"result.memory_trace".p(), result.memory_trace.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                        243,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t = has_substr::<97>(Ptr::new(rt::literal(b"Actual:    liftoff  func     0:0x61   mem 0 i32.store    to   0000000000000002 val:  i32:3 / 0x3\0"))));
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"result.memory_trace".p(), result.memory_trace.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                        247,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true_2!(
            result.global_trace.empty(),
            c"../../test/unittests/wasm/wasm-tracing-unittest.cc",
            c"result.global_trace.empty()",
            248
        );
    }
}

pub static WASM_TRACING_TEST_TEST_TRACING_MEMORY_ADDRESS_DIFF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_tracing_test_test_tracing_memory_address_diff_test_test_info() {
    *WASM_TRACING_TEST_TEST_TRACING_MEMORY_ADDRESS_DIFF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmTracingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestTracingMemoryAddressDiff".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 218)).0), get_type_id_wasm_tracing_test(), SuiteApiResolver::<WasmTracingTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), 218), SuiteApiResolver::<WasmTracingTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), 218), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmTracingTestTestTracingMemoryAddressDiffTest>(TestFactoryImpl::<WasmTracingTestTestTracingMemoryAddressDiffTest>::new_wasm_tracing_test_test_tracing_memory_address_diff_test())).0).release().cast())
    };
}

impl WasmTracingTestTestTracingMemoryAddressDiffTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmTracingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_TRACING_TEST_TEST_TRACING_MEMORY_ADDRESS_DIFF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmTracingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmTracingTestTestTracingMemoryAddressDiffTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingGlobalValueDiffTest {
    pub base: WasmTracingTest,
}

rt::derives!(WasmTracingTestTestTracingGlobalValueDiffTest, base: WasmTracingTest);

impl WasmTracingTestTestTracingGlobalValueDiffTest {
    pub unsafe fn test_body(&self) {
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
        rt::object!(WasmTracingTestResult, mut result = self.run_tracing_diff_test(vector_of_2(code_a.p()).to_vector(), vector_of_2(code_b.p()).to_vector()));
        expect_true!(
            result.rerun_with_tracing,
            c"../../test/unittests/wasm/wasm-tracing-unittest.cc",
            c"result.rerun_with_tracing",
            261
        );
        expect_true!(
            result.memory_trace.empty(),
            c"../../test/unittests/wasm/wasm-tracing-unittest.cc",
            c"result.memory_trace.empty()",
            262
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    PolymorphicMatcher<HasSubstrMatcher>,
                    t = has_substr::<32>(Ptr::new(rt::literal(b"Found 2 mismatches in 2 entries\0")))
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"result.global_trace".p(), result.global_trace.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                        264,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    PolymorphicMatcher<HasSubstrMatcher>,
                    t = has_substr::<62>(Ptr::new(rt::literal(
                        b"Reference: liftoff  func     0:0x5b   global.set 0 val: i32:8\0"
                    )))
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"result.global_trace".p(), result.global_trace.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                        268,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                PolymorphicMatcher<HasSubstrMatcher>,
                t = has_substr::<62>(Ptr::new(rt::literal(
                    b"Actual:    liftoff  func     0:0x5b   global.set 0 val: i32:7\0"
                )))
            );
            rt::object!(
                PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
            );
            t_2.call_string::<false>(gtest_ar.p(), c"result.global_trace".p(), result.global_trace.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                    272,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WASM_TRACING_TEST_TEST_TRACING_GLOBAL_VALUE_DIFF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_tracing_test_test_tracing_global_value_diff_test_test_info() {
    *WASM_TRACING_TEST_TEST_TRACING_GLOBAL_VALUE_DIFF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmTracingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestTracingGlobalValueDiff".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 251)).0), get_type_id_wasm_tracing_test(), SuiteApiResolver::<WasmTracingTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), 251), SuiteApiResolver::<WasmTracingTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), 251), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmTracingTestTestTracingGlobalValueDiffTest>(TestFactoryImpl::<WasmTracingTestTestTracingGlobalValueDiffTest>::new_wasm_tracing_test_test_tracing_global_value_diff_test())).0).release().cast())
    };
}

impl WasmTracingTestTestTracingGlobalValueDiffTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmTracingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_TRACING_TEST_TEST_TRACING_GLOBAL_VALUE_DIFF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmTracingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmTracingTestTestTracingGlobalValueDiffTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingGlobalRefValueDiffTest {
    pub base: WasmTracingTest,
}

rt::derives!(WasmTracingTestTestTracingGlobalRefValueDiffTest, base: WasmTracingTest);

impl WasmTracingTestTestTracingGlobalRefValueDiffTest {
    pub unsafe fn test_body(&self) {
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
        rt::object!(WasmTracingTestResult, mut result = self.run_tracing_diff_test(vector_of_2(code_a.p()).to_vector(), vector_of_2(code_b.p()).to_vector()));
        expect_true!(
            result.rerun_with_tracing,
            c"../../test/unittests/wasm/wasm-tracing-unittest.cc",
            c"result.rerun_with_tracing",
            288
        );
        expect_true!(
            result.memory_trace.empty(),
            c"../../test/unittests/wasm/wasm-tracing-unittest.cc",
            c"result.memory_trace.empty()",
            289
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    PolymorphicMatcher<HasSubstrMatcher>,
                    t = has_substr::<33>(Ptr::new(rt::literal(b"Traces are identical (1 entries)\0")))
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"result.global_trace".p(), result.global_trace.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                        291,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                PolymorphicMatcher<HasSubstrMatcher>,
                t = has_substr::<54>(Ptr::new(rt::literal(b"liftoff  func     0:0x5e   global.set 1 val: (ref 32)\0")))
            );
            rt::object!(
                PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
            );
            t_2.call_string::<false>(gtest_ar.p(), c"result.global_trace".p(), result.global_trace.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                    294,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WASM_TRACING_TEST_TEST_TRACING_GLOBAL_REF_VALUE_DIFF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_tracing_test_test_tracing_global_ref_value_diff_test_test_info() {
    *WASM_TRACING_TEST_TEST_TRACING_GLOBAL_REF_VALUE_DIFF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmTracingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestTracingGlobalRefValueDiff".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 275)).0), get_type_id_wasm_tracing_test(), SuiteApiResolver::<WasmTracingTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), 275), SuiteApiResolver::<WasmTracingTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), 275), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmTracingTestTestTracingGlobalRefValueDiffTest>(TestFactoryImpl::<WasmTracingTestTestTracingGlobalRefValueDiffTest>::new_wasm_tracing_test_test_tracing_global_ref_value_diff_test())).0).release().cast())
    };
}

impl WasmTracingTestTestTracingGlobalRefValueDiffTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmTracingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_TRACING_TEST_TEST_TRACING_GLOBAL_REF_VALUE_DIFF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmTracingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmTracingTestTestTracingGlobalRefValueDiffTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestTestTracingManyMismatchesTest {
    pub base: WasmTracingTest,
}

rt::derives!(WasmTracingTestTestTracingManyMismatchesTest, base: WasmTracingTest);

impl WasmTracingTestTestTracingManyMismatchesTest {
    pub unsafe fn test_body(&self) {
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
        rt::object!(WasmTracingTestResult, mut result = self.run_tracing_diff_test(vector_of_2(code_a.p()).to_vector(), vector_of_2(code_b.p()).to_vector()));
        expect_true!(
            result.rerun_with_tracing,
            c"../../test/unittests/wasm/wasm-tracing-unittest.cc",
            c"result.rerun_with_tracing",
            349
        );
        expect_true!(
            result.global_trace.empty(),
            c"../../test/unittests/wasm/wasm-tracing-unittest.cc",
            c"result.global_trace.empty()",
            350
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    PolymorphicMatcher<HasSubstrMatcher>,
                    t = has_substr::<36>(Ptr::new(rt::literal(b"Found 65 mismatches in 100 entries.\0")))
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"result.memory_trace".p(), result.memory_trace.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                        352,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    PolymorphicMatcher<HasSubstrMatcher>,
                    t = has_substr::<44>(Ptr::new(rt::literal(b"Context around the first mismatch at line 7\0")))
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"result.memory_trace".p(), result.memory_trace.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                        354,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(PolymorphicMatcher<HasSubstrMatcher>, t = has_substr::<106>(Ptr::new(rt::literal(b"Match    at line 6: liftoff  func     0:0x75   mem 0 i32.store    to   0000000000000000 val:  i32:5 / 0x5\0"))));
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"result.memory_trace".p(), result.memory_trace.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                        360,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    PolymorphicMatcher<HasSubstrMatcher>,
                    t = has_substr::<26>(Ptr::new(rt::literal(b"[...]\nMismatch at line 71\0")))
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
                );
                t_2.call_string::<false>(gtest_ar.p(), c"result.memory_trace".p(), result.memory_trace.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                        361,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                PolymorphicMatcher<HasSubstrMatcher>,
                t = has_substr::<35>(Ptr::new(rt::literal(b"[... 15 more mismatches not shown]\0")))
            );
            rt::object!(
                PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
                t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<HasSubstrMatcher>>(t)
            );
            t_2.call_string::<false>(gtest_ar.p(), c"result.memory_trace".p(), result.memory_trace.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(),
                    363,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WASM_TRACING_TEST_TEST_TRACING_MANY_MISMATCHES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_tracing_test_test_tracing_many_mismatches_test_test_info() {
    *WASM_TRACING_TEST_TEST_TRACING_MANY_MISMATCHES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmTracingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestTracingManyMismatches".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 297)).0), get_type_id_wasm_tracing_test(), SuiteApiResolver::<WasmTracingTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), 297), SuiteApiResolver::<WasmTracingTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-tracing-unittest.cc".p(), 297), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmTracingTestTestTracingManyMismatchesTest>(TestFactoryImpl::<WasmTracingTestTestTracingManyMismatchesTest>::new_wasm_tracing_test_test_tracing_many_mismatches_test())).0).release().cast())
    };
}

impl WasmTracingTestTestTracingManyMismatchesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmTracingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_TRACING_TEST_TEST_TRACING_MANY_MISMATCHES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmTracingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmTracingTestTestTracingManyMismatchesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
