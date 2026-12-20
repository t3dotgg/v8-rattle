// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-tracing-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_71fa_071fa, __Cr_unique_ptr_a9b4_ba9b4, make_unique_T_712, unique_ptr_3e59, unique_ptr_445d,
    unique_ptr_const_i8_array, unique_ptr_e819, unique_ptr_f064,
};
use crate::lib::__optional::optional::optional_Ptr;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{GlobalTrace, MemoryTrace};
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_VectorOf_T_256_260ef, base_Vector_d161b};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::struct_types::{StructTypeBase_BuilderImpl_StructType_ValueType_Zone, kComputeOffsets};
use crate::src::wasm::value_type::{ValueType, kI32, kNoSuperType, ref_type_kind};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::kVoidCode;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_init_expr::WasmInitExpr;
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_objects::{WasmInstanceObject, WasmModuleObject, WasmTrustedInstanceData};
use crate::src::wasm::wasm_opcodes::{
    kExprBr, kExprBrIf, kExprDrop, kExprElse, kExprEnd, kExprGlobalGet, kExprGlobalSet, kExprI32Add, kExprI32Const,
    kExprI32Eq, kExprI32GeU, kExprI32LeU, kExprIf, kExprLocalGet, kExprLocalSet, kExprLoop, kExprStructNew, kGCPrefix,
};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::src::wasm::wasm_tracing::GetWasmTracesForTesting;
use crate::test_::common::copies::src::base::vector::VectorOf_ZoneBuffer_ref;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::wasm::fuzzer_common::{
    CompareAndPrintGlobalTraces, CompareAndPrintMemoryTraces, GlobalsMatch, MemoriesMatch,
};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::{LoadStoreOpcodeOf, ToByte};
use crate::test_::common::wasm::wasm_module_runner::{CallWasmFunctionForTesting, CompileForTesting};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    HasSubstrMatcher_string, MakePredicateFormatterFromMatcher_6e65,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmTracingTest;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithContextMixin, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    HasSubstr, PredicateFormatterFromMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTestResult {
    pub memory_trace: basic_string<i8>,
    pub global_trace: basic_string<i8>,
    pub rerun_with_tracing: bool,
}

impl rt::Destroy for WasmTracingTestResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmTracingTestResult) { WasmTracingTestResult::dtor(this) }
}

impl WasmTracingTestResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).global_trace);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).memory_trace);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest {
    pub base: WithZoneMixin<WithContextMixin<TestWithIsolate>>,
    pub sigs_: TestSignatures,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest_vtable {
    pub destroy: unsafe fn(*mut WasmTracingTest),
    pub delete: unsafe fn(*mut WasmTracingTest),
    pub SetUp: unsafe fn(*mut WasmTracingTest),
    pub TearDown: unsafe fn(*mut WasmTracingTest),
    pub TestBody: unsafe fn(*mut WasmTracingTest),
    pub Setup: unsafe fn(*mut WasmTracingTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmTracingTest_VTABLE: rt::Const<(rt::VTable<WasmTracingTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTracingTest_vtable {
        destroy: WasmTracingTest::dtor,
        delete: |p0| unsafe {
            WasmTracingTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmTracingTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_b9332(
            this as *mut WithZoneMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) = &raw const WasmTracingTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_1aaf9(
            this as *mut WithZoneMixin<WithContextMixin<TestWithIsolate>>,
        );
    }

    #[inline]
    pub unsafe fn RunTracingDiffTest(
        ret: *mut WasmTracingTestResult,
        this: *mut Self,
        code_a: base_Vector_d161b<u8>,
        code_b: base_Vector_d161b<u8>,
    ) {
        rt::local!(disable_native_module_cache, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            disable_native_module_cache,
            &raw mut (*v8_flags.p()).wasm_native_module_cache,
            false,
        );
        let _disable_native_module_cache = rt::guard(disable_native_module_cache);
        <basic_string<i8>>::ctor(&raw mut (*ret).memory_trace);
        <basic_string<i8>>::ctor(&raw mut (*ret).global_trace);
        (*ret).rerun_with_tracing = false;
        let _result = rt::guard(ret);
        let v8_isolate = TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut Isolate;
        let _handle_scope = rt::scoped(HandleScope::new(v8_isolate));
        let instance_a = Self::CompileAndRun(this, TestSignatures::v_v(), code_a, std::ptr::null_mut::<optional_Ptr>());
        let instance_b = Self::CompileAndRun(this, TestSignatures::v_v(), code_b, std::ptr::null_mut::<optional_Ptr>());
        let instance_data_a = WasmInstanceObject::trusted_data(
            instance_a.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(v8_isolate),
        );
        let instance_data_b = WasmInstanceObject::trusted_data(
            instance_b.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(v8_isolate),
        );
        let module_a = WasmTrustedInstanceData::module(instance_data_a.op_arrow());
        let globals_match = GlobalsMatch(v8_isolate, module_a, instance_data_a, instance_data_b, false);
        let memories_match = MemoriesMatch(v8_isolate, module_a, instance_data_a, instance_data_b, false);
        if globals_match && memories_match {
            core::mem::forget(_result);
            return;
        }
        (*ret).rerun_with_tracing = true;
        let should_trace_globals = !globals_match;
        let should_trace_memory = !memories_match;
        rt::local!(enable_tracing_globals, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            enable_tracing_globals,
            &raw mut (*v8_flags.p()).trace_wasm_globals,
            should_trace_globals,
        );
        let _enable_tracing_globals = rt::guard(enable_tracing_globals);
        rt::local!(enable_tracing_memories, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            enable_tracing_memories,
            &raw mut (*v8_flags.p()).trace_wasm_memory,
            should_trace_memory,
        );
        let _enable_tracing_memories = rt::guard(enable_tracing_memories);
        let traces = GetWasmTracesForTesting();
        (*traces).should_store_trace = true;
        let mut native_module = optional_Ptr::__Cr_new_5e35f();
        let _native_module = rt::guard(&raw mut native_module);
        Self::CompileAndRun(this, TestSignatures::v_v(), code_a, &raw mut native_module);
        let mut memory_trace_a = MemoryTrace::__Cr_new_T_8c437(&raw mut (*traces).memory_trace);
        let _memory_trace_a = rt::guard(&raw mut memory_trace_a);
        let mut global_trace_a = GlobalTrace::__Cr_new_T_8c437(&raw mut (*traces).global_trace);
        let _global_trace_a = rt::guard(&raw mut global_trace_a);
        MemoryTrace::__Cr_clear_b473f(&raw mut (*traces).memory_trace);
        GlobalTrace::__Cr_clear_b473f(&raw mut (*traces).global_trace);
        Self::CompileAndRun(this, TestSignatures::v_v(), code_b, std::ptr::null_mut::<optional_Ptr>());
        let mut memory_trace_b = MemoryTrace::__Cr_new_T_8c437(&raw mut (*traces).memory_trace);
        let _memory_trace_b = rt::guard(&raw mut memory_trace_b);
        let mut global_trace_b = GlobalTrace::__Cr_new_T_8c437(&raw mut (*traces).global_trace);
        let _global_trace_b = rt::guard(&raw mut global_trace_b);
        MemoryTrace::__Cr_clear_b473f(&raw mut (*traces).memory_trace);
        GlobalTrace::__Cr_clear_b473f(&raw mut (*traces).global_trace);
        if should_trace_memory {
            rt::local!(memory_ss, ostringstream);
            ostringstream::ctor(memory_ss);
            let _memory_ss = rt::guard(memory_ss);
            CompareAndPrintMemoryTraces(
                &raw mut memory_trace_a,
                &raw mut memory_trace_b,
                CppGCManaged_Ptr::<NativeModule>::raw(optional_Ptr::__Cr_op_arrow_85e75(&raw mut native_module)),
                memory_ss as *mut ostream,
            );
            {
                rt::temp!(t_1, basic_string<i8>);
                ostringstream::str__const(t_1.p(), memory_ss);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).memory_trace, t_1.live());
            }
        }
        if should_trace_globals {
            rt::local!(global_ss, ostringstream);
            ostringstream::ctor(global_ss);
            let _global_ss = rt::guard(global_ss);
            CompareAndPrintGlobalTraces(
                &raw mut global_trace_a,
                &raw mut global_trace_b,
                CppGCManaged_Ptr::<NativeModule>::raw(optional_Ptr::__Cr_op_arrow_85e75(&raw mut native_module)),
                global_ss as *mut ostream,
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                ostringstream::str__const(t_2.p(), global_ss);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).global_trace, t_2.live());
            }
        }
        (*traces).should_store_trace = false;
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn CompileAndRun(
        this: *mut Self,
        sig: *const Signature<ValueType>,
        code: base_Vector_d161b<u8>,
        native_module: *mut optional_Ptr,
    ) -> DirectHandle<WasmInstanceObject> {
        rt::local!(builder, WasmModuleBuilder);
        WasmModuleBuilder::ctor(
            builder,
            WithZoneMixin::<WithContextMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithContextMixin<TestWithIsolate>>,
            ),
        );
        let _builder = rt::guard(builder);
        WasmModuleBuilder::AddMemory(builder, 1);
        let i32_ = ValueType::Primitive(kI32);
        WasmModuleBuilder::AddGlobal(builder, i32_, true, WasmInitExpr::DefaultValue(i32_));
        let mut type_builder = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::new(
            WithZoneMixin::<WithContextMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithContextMixin<TestWithIsolate>>,
            ),
            1,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        StructTypeBase_BuilderImpl_StructType_ValueType_Zone::AddField(&raw mut type_builder, i32_, true, 0);
        let struct_type = StructTypeBase_BuilderImpl_StructType_ValueType_Zone::wasm_Build_ComputeOffsets_0acf5(
            &raw mut type_builder,
            kComputeOffsets,
        );
        let struct_type_index = WasmModuleBuilder::AddStructType(builder, struct_type, false, kNoSuperType);
        let struct_ref = ValueType::Ref_ModuleTypeIndex(
            struct_type_index,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            ref_type_kind::kStruct,
        );
        WasmModuleBuilder::AddGlobal(builder, struct_ref, true, WasmInitExpr::StructNewDefault(struct_type_index));
        let f = WasmModuleBuilder::AddFunction(builder, sig);
        WasmFunctionBuilder::AddLocal(f, ValueType::Primitive(kI32));
        WasmModuleBuilder::AddExport(
            WasmFunctionBuilder::builder(f),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"main".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            f,
        );
        WasmFunctionBuilder::EmitCode_u8_ptr(f, code.data(), code.size() as u32);
        let mut buffer = ZoneBuffer::new(
            WithZoneMixin::<WithContextMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithContextMixin<TestWithIsolate>>,
            ),
            ZoneBuffer::kInitialSize,
        );
        WasmModuleBuilder::WriteTo(builder, &raw mut buffer);
        let v8_isolate = TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut Isolate;
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(thrower, v8_isolate, c"CompileAndRun".as_ptr());
        let _thrower = rt::guard(thrower);
        let module =
            CompileForTesting(v8_isolate, thrower, VectorOf_ZoneBuffer_ref(&raw mut buffer).to_Vector_const_u8_u8())
                .ToHandleChecked();
        rt::check!(!module.is_null(), V8_Fatal, c"!module.is_null()");
        if !native_module.is_null() {
            optional_Ptr::emplace_Ptr_0(
                native_module,
                &mut rt::scoped(WasmModuleObject::native_module(
                    module.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ))
                .0,
            );
        }
        let instance = WasmEngine::SyncInstantiate(
            GetWasmEngine(),
            v8_isolate,
            thrower,
            module,
            MaybeDirectHandle::<JSReceiver>::new(),
            MaybeDirectHandle::<Map>::new(),
        )
        .ToHandleChecked();
        rt::check!(!instance.is_null(), V8_Fatal, c"!instance.is_null()");
        CallWasmFunctionForTesting(
            v8_isolate,
            instance,
            c"main".as_ptr(),
            base_Vector_d161b::<DirectHandle<Object>>::new(),
            std::ptr::null_mut::<unique_ptr_const_i8_array>(),
        );
        instance
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest_TestTracingNoDiff_Test {
    pub base: WasmTracingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest_TestTracingNoDiff_Test_vtable {
    pub destroy: unsafe fn(*mut WasmTracingTest_TestTracingNoDiff_Test),
    pub delete: unsafe fn(*mut WasmTracingTest_TestTracingNoDiff_Test),
    pub SetUp: unsafe fn(*mut WasmTracingTest_TestTracingNoDiff_Test),
    pub TearDown: unsafe fn(*mut WasmTracingTest_TestTracingNoDiff_Test),
    pub TestBody: unsafe fn(*mut WasmTracingTest_TestTracingNoDiff_Test),
    pub Setup: unsafe fn(*mut WasmTracingTest_TestTracingNoDiff_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmTracingTest_TestTracingNoDiff_Test_VTABLE: rt::Const<(
    rt::VTable<WasmTracingTest_TestTracingNoDiff_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTracingTest_TestTracingNoDiff_Test_vtable {
        destroy: WasmTracingTest_TestTracingNoDiff_Test::dtor,
        delete: |p0| unsafe {
            WasmTracingTest_TestTracingNoDiff_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmTracingTest_TestTracingNoDiff_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmTracingTest_TestTracingNoDiff_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut code: [u8; 37] = [
            kExprI32Const as u8,
            ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32Const as u8,
            ((3i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
            LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
            0,
            0,
            kExprI32Const as u8,
            ((7i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprGlobalSet as u8,
            0,
            kExprI32Const as u8,
            ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
            0,
            0,
            kExprGlobalGet as u8,
            0,
            kExprDrop as u8,
            kExprDrop as u8,
            kExprEnd as u8,
        ];
        let mut result = rt::room!(WasmTracingTestResult);
        WasmTracingTest::RunTracingDiffTest(
            &raw mut result,
            this as *mut WasmTracingTest,
            base_VectorOf_T_256_260ef::<u8, 37>(&raw mut code).to_Vector_const_u8_u8(),
            base_VectorOf_T_256_260ef::<u8, 37>(&raw mut code).to_Vector_const_u8_u8(),
        );
        let _result = rt::guard(&raw mut result);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.rerun_with_tracing),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        180,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.rerun_with_tracing".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(<basic_string<i8>>::__Cr_empty_const_672c8(
                    &raw const result.memory_trace,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        181,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.memory_trace.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(<basic_string<i8>>::__Cr_empty_const_672c8(
                    &raw const result.global_trace,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        182,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.global_trace.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmTracingTest::ctor(this as *mut WasmTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmTracingTest_TestTracingNoDiff_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmTracingTest_TestTracingNoDiff_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmTracingTest_TestTracingNoDiff_Test_test_info_() {
    *WasmTracingTest_TestTracingNoDiff_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_445d);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TestTracingNoDiff".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_WasmTracingTest(),
                SuiteApiResolver::<WasmTracingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                    168,
                ),
                SuiteApiResolver::<WasmTracingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                    168,
                ),
                unique_ptr_445d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmTracingTest_TestTracingNoDiff_Test>>(
                        TestFactoryImpl::<WasmTracingTest_TestTracingNoDiff_Test>::internal_new_48251(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmTracingTest_TestTracingNoDiff_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmTracingTest::dtor(this as *mut WasmTracingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest_TestTracingMemoryValueDiff_Test {
    pub base: WasmTracingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest_TestTracingMemoryValueDiff_Test_vtable {
    pub destroy: unsafe fn(*mut WasmTracingTest_TestTracingMemoryValueDiff_Test),
    pub delete: unsafe fn(*mut WasmTracingTest_TestTracingMemoryValueDiff_Test),
    pub SetUp: unsafe fn(*mut WasmTracingTest_TestTracingMemoryValueDiff_Test),
    pub TearDown: unsafe fn(*mut WasmTracingTest_TestTracingMemoryValueDiff_Test),
    pub TestBody: unsafe fn(*mut WasmTracingTest_TestTracingMemoryValueDiff_Test),
    pub Setup:
        unsafe fn(*mut WasmTracingTest_TestTracingMemoryValueDiff_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmTracingTest_TestTracingMemoryValueDiff_Test_VTABLE: rt::Const<(
    rt::VTable<WasmTracingTest_TestTracingMemoryValueDiff_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTracingTest_TestTracingMemoryValueDiff_Test_vtable {
        destroy: WasmTracingTest_TestTracingMemoryValueDiff_Test::dtor,
        delete: |p0| unsafe {
            WasmTracingTest_TestTracingMemoryValueDiff_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmTracingTest_TestTracingMemoryValueDiff_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmTracingTest_TestTracingMemoryValueDiff_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Test with both a store and a load, with the store value differing.
        let mut code_a: [u8; 26] = [
            kExprI32Const as u8,
            ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32Const as u8,
            ((3i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
            LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
            0,
            0,
            kExprI32Const as u8,
            ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
            0,
            0,
            kExprDrop as u8,
            kExprEnd as u8,
        ];
        let mut code_b: [u8; 26] = [
            kExprI32Const as u8,
            ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32Const as u8,
            ((4i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
            LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
            0,
            0,
            kExprI32Const as u8,
            ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
            0,
            0,
            kExprDrop as u8,
            kExprEnd as u8,
        ];
        let mut result = rt::room!(WasmTracingTestResult);
        WasmTracingTest::RunTracingDiffTest(
            &raw mut result,
            this as *mut WasmTracingTest,
            base_VectorOf_T_256_260ef::<u8, 26>(&raw mut code_a).to_Vector_const_u8_u8(),
            base_VectorOf_T_256_260ef::<u8, 26>(&raw mut code_b).to_Vector_const_u8_u8(),
        );
        let _result = rt::guard(&raw mut result);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.rerun_with_tracing),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        204,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.rerun_with_tracing".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_5.p(), {
                    HasSubstr::<32>(t_6.p(), c"Found 2 mismatches in 2 entries".as_ptr() as *const [i8; 32]);
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_5.live(), c"result.memory_trace".as_ptr(), &raw const result.memory_trace);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_11, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_10, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_10.p(), {
                    HasSubstr::<97>(t_11.p(), c"Reference: liftoff  func     0:0x61   mem 0 i32.store    to   0000000000000000 val:  i32:4 / 0x4".as_ptr() as *const [i8; 97]);
                    t_11.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_10.live(), c"result.memory_trace".as_ptr(), &raw const result.memory_trace);
            }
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
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_15, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_15.p(), {
                    HasSubstr::<97>(t_16.p(), c"Actual:    liftoff  func     0:0x61   mem 0 i32.store    to   0000000000000000 val:  i32:3 / 0x3".as_ptr() as *const [i8; 97]);
                    t_16.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_15.live(), c"result.memory_trace".as_ptr(), &raw const result.memory_trace);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(<basic_string<i8>>::__Cr_empty_const_672c8(
                    &raw const result.global_trace,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_23, basic_string<i8>);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        215,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_23.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.global_trace.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_23.live()
                        }),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmTracingTest::ctor(this as *mut WasmTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmTracingTest_TestTracingMemoryValueDiff_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmTracingTest_TestTracingMemoryValueDiff_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmTracingTest_TestTracingMemoryValueDiff_Test_test_info_() {
    *WasmTracingTest_TestTracingMemoryValueDiff_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3e59);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestTracingMemoryValueDiff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmTracingTest(),
            SuiteApiResolver::<WasmTracingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                185,
            ),
            SuiteApiResolver::<WasmTracingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                185,
            ),
            unique_ptr_3e59::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmTracingTest_TestTracingMemoryValueDiff_Test>>(
                    TestFactoryImpl::<WasmTracingTest_TestTracingMemoryValueDiff_Test>::internal_new_c27e3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTracingTest_TestTracingMemoryValueDiff_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmTracingTest::dtor(this as *mut WasmTracingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest_TestTracingMemoryAddressDiff_Test {
    pub base: WasmTracingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest_TestTracingMemoryAddressDiff_Test_vtable {
    pub destroy: unsafe fn(*mut WasmTracingTest_TestTracingMemoryAddressDiff_Test),
    pub delete: unsafe fn(*mut WasmTracingTest_TestTracingMemoryAddressDiff_Test),
    pub SetUp: unsafe fn(*mut WasmTracingTest_TestTracingMemoryAddressDiff_Test),
    pub TearDown: unsafe fn(*mut WasmTracingTest_TestTracingMemoryAddressDiff_Test),
    pub TestBody: unsafe fn(*mut WasmTracingTest_TestTracingMemoryAddressDiff_Test),
    pub Setup:
        unsafe fn(*mut WasmTracingTest_TestTracingMemoryAddressDiff_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmTracingTest_TestTracingMemoryAddressDiff_Test_VTABLE: rt::Const<(
    rt::VTable<WasmTracingTest_TestTracingMemoryAddressDiff_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTracingTest_TestTracingMemoryAddressDiff_Test_vtable {
        destroy: WasmTracingTest_TestTracingMemoryAddressDiff_Test::dtor,
        delete: |p0| unsafe {
            WasmTracingTest_TestTracingMemoryAddressDiff_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmTracingTest_TestTracingMemoryAddressDiff_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmTracingTest_TestTracingMemoryAddressDiff_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Test with both a store and a load, with the addresses differing.
        let mut code_a: [u8; 26] = [
            kExprI32Const as u8,
            ((2i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32Const as u8,
            ((3i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
            LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
            0,
            0,
            kExprI32Const as u8,
            ((2i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
            LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
            0,
            0,
            kExprDrop as u8,
            kExprEnd as u8,
        ];
        let mut code_b: [u8; 26] = [
            kExprI32Const as u8,
            ((4i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32Const as u8,
            ((3i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
            LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
            0,
            0,
            kExprI32Const as u8,
            ((4i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((4i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((4i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((4i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((4i32 >> 28) & ((1 << 7) - 1)) as u8,
            LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
            0,
            0,
            kExprDrop as u8,
            kExprEnd as u8,
        ];
        let mut result = rt::room!(WasmTracingTestResult);
        WasmTracingTest::RunTracingDiffTest(
            &raw mut result,
            this as *mut WasmTracingTest,
            base_VectorOf_T_256_260ef::<u8, 26>(&raw mut code_a).to_Vector_const_u8_u8(),
            base_VectorOf_T_256_260ef::<u8, 26>(&raw mut code_b).to_Vector_const_u8_u8(),
        );
        let _result = rt::guard(&raw mut result);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.rerun_with_tracing),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        237,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.rerun_with_tracing".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_5.p(), {
                    HasSubstr::<32>(t_6.p(), c"Found 2 mismatches in 2 entries".as_ptr() as *const [i8; 32]);
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_5.live(), c"result.memory_trace".as_ptr(), &raw const result.memory_trace);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_11, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_10, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_10.p(), {
                    HasSubstr::<97>(t_11.p(), c"Reference: liftoff  func     0:0x61   mem 0 i32.store    to   0000000000000004 val:  i32:3 / 0x3".as_ptr() as *const [i8; 97]);
                    t_11.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_10.live(), c"result.memory_trace".as_ptr(), &raw const result.memory_trace);
            }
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
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_16, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_15, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_15.p(), {
                    HasSubstr::<97>(t_16.p(), c"Actual:    liftoff  func     0:0x61   mem 0 i32.store    to   0000000000000002 val:  i32:3 / 0x3".as_ptr() as *const [i8; 97]);
                    t_16.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_15.live(), c"result.memory_trace".as_ptr(), &raw const result.memory_trace);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        247,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(<basic_string<i8>>::__Cr_empty_const_672c8(
                    &raw const result.global_trace,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_23, basic_string<i8>);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        248,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_23.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.global_trace.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_23.live()
                        }),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmTracingTest::ctor(this as *mut WasmTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmTracingTest_TestTracingMemoryAddressDiff_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmTracingTest_TestTracingMemoryAddressDiff_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmTracingTest_TestTracingMemoryAddressDiff_Test_test_info_() {
    *WasmTracingTest_TestTracingMemoryAddressDiff_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a9b4_ba9b4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestTracingMemoryAddressDiff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmTracingTest(),
            SuiteApiResolver::<WasmTracingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                218,
            ),
            SuiteApiResolver::<WasmTracingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                218,
            ),
            __Cr_unique_ptr_a9b4_ba9b4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmTracingTest_TestTracingMemoryAddressDiff_Test>>(
                    TestFactoryImpl::<WasmTracingTest_TestTracingMemoryAddressDiff_Test>::internal_new_498f6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTracingTest_TestTracingMemoryAddressDiff_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmTracingTest::dtor(this as *mut WasmTracingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest_TestTracingGlobalValueDiff_Test {
    pub base: WasmTracingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest_TestTracingGlobalValueDiff_Test_vtable {
    pub destroy: unsafe fn(*mut WasmTracingTest_TestTracingGlobalValueDiff_Test),
    pub delete: unsafe fn(*mut WasmTracingTest_TestTracingGlobalValueDiff_Test),
    pub SetUp: unsafe fn(*mut WasmTracingTest_TestTracingGlobalValueDiff_Test),
    pub TearDown: unsafe fn(*mut WasmTracingTest_TestTracingGlobalValueDiff_Test),
    pub TestBody: unsafe fn(*mut WasmTracingTest_TestTracingGlobalValueDiff_Test),
    pub Setup:
        unsafe fn(*mut WasmTracingTest_TestTracingGlobalValueDiff_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmTracingTest_TestTracingGlobalValueDiff_Test_VTABLE: rt::Const<(
    rt::VTable<WasmTracingTest_TestTracingGlobalValueDiff_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTracingTest_TestTracingGlobalValueDiff_Test_vtable {
        destroy: WasmTracingTest_TestTracingGlobalValueDiff_Test::dtor,
        delete: |p0| unsafe {
            WasmTracingTest_TestTracingGlobalValueDiff_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmTracingTest_TestTracingGlobalValueDiff_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmTracingTest_TestTracingGlobalValueDiff_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut code_a: [u8; 12] = [
            kExprI32Const as u8,
            ((7i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprGlobalSet as u8,
            0,
            kExprGlobalGet as u8,
            0,
            kExprDrop as u8,
            kExprEnd as u8,
        ];
        let mut code_b: [u8; 12] = [
            kExprI32Const as u8,
            ((8i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprGlobalSet as u8,
            0,
            kExprGlobalGet as u8,
            0,
            kExprDrop as u8,
            kExprEnd as u8,
        ];
        let mut result = rt::room!(WasmTracingTestResult);
        WasmTracingTest::RunTracingDiffTest(
            &raw mut result,
            this as *mut WasmTracingTest,
            base_VectorOf_T_256_260ef::<u8, 12>(&raw mut code_a).to_Vector_const_u8_u8(),
            base_VectorOf_T_256_260ef::<u8, 12>(&raw mut code_b).to_Vector_const_u8_u8(),
        );
        let _result = rt::guard(&raw mut result);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.rerun_with_tracing),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        261,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.rerun_with_tracing".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(<basic_string<i8>>::__Cr_empty_const_672c8(
                    &raw const result.memory_trace,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        262,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.memory_trace.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_9, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_9.p(), {
                    HasSubstr::<32>(t_10.p(), c"Found 2 mismatches in 2 entries".as_ptr() as *const [i8; 32]);
                    t_10.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_9.live(), c"result.global_trace".as_ptr(), &raw const result.global_trace);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        264,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_15, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_14, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_14.p(), {
                    HasSubstr::<62>(
                        t_15.p(),
                        c"Reference: liftoff  func     0:0x5b   global.set 0 val: i32:8".as_ptr() as *const [i8; 62],
                    );
                    t_15.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_14.live(), c"result.global_trace".as_ptr(), &raw const result.global_trace);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        268,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_20, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_19, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_19.p(), {
                    HasSubstr::<62>(
                        t_20.p(),
                        c"Actual:    liftoff  func     0:0x5b   global.set 0 val: i32:7".as_ptr() as *const [i8; 62],
                    );
                    t_20.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_19.live(), c"result.global_trace".as_ptr(), &raw const result.global_trace);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmTracingTest::ctor(this as *mut WasmTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmTracingTest_TestTracingGlobalValueDiff_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmTracingTest_TestTracingGlobalValueDiff_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmTracingTest_TestTracingGlobalValueDiff_Test_test_info_() {
    *WasmTracingTest_TestTracingGlobalValueDiff_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_71fa_071fa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestTracingGlobalValueDiff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmTracingTest(),
            SuiteApiResolver::<WasmTracingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                251,
            ),
            SuiteApiResolver::<WasmTracingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                251,
            ),
            __Cr_unique_ptr_71fa_071fa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmTracingTest_TestTracingGlobalValueDiff_Test>>(
                    TestFactoryImpl::<WasmTracingTest_TestTracingGlobalValueDiff_Test>::internal_new_8e4f9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTracingTest_TestTracingGlobalValueDiff_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmTracingTest::dtor(this as *mut WasmTracingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest_TestTracingGlobalRefValueDiff_Test {
    pub base: WasmTracingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest_TestTracingGlobalRefValueDiff_Test_vtable {
    pub destroy: unsafe fn(*mut WasmTracingTest_TestTracingGlobalRefValueDiff_Test),
    pub delete: unsafe fn(*mut WasmTracingTest_TestTracingGlobalRefValueDiff_Test),
    pub SetUp: unsafe fn(*mut WasmTracingTest_TestTracingGlobalRefValueDiff_Test),
    pub TearDown: unsafe fn(*mut WasmTracingTest_TestTracingGlobalRefValueDiff_Test),
    pub TestBody: unsafe fn(*mut WasmTracingTest_TestTracingGlobalRefValueDiff_Test),
    pub Setup:
        unsafe fn(*mut WasmTracingTest_TestTracingGlobalRefValueDiff_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmTracingTest_TestTracingGlobalRefValueDiff_Test_VTABLE: rt::Const<(
    rt::VTable<WasmTracingTest_TestTracingGlobalRefValueDiff_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTracingTest_TestTracingGlobalRefValueDiff_Test_vtable {
        destroy: WasmTracingTest_TestTracingGlobalRefValueDiff_Test::dtor,
        delete: |p0| unsafe {
            WasmTracingTest_TestTracingGlobalRefValueDiff_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmTracingTest_TestTracingGlobalRefValueDiff_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmTracingTest_TestTracingGlobalRefValueDiff_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut code_a: [u8; 12] = [
            kExprI32Const as u8,
            ((7i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
            kGCPrefix as u8,
            kExprStructNew as u8,
            ToByte(0),
            kExprGlobalSet as u8,
            1,
            kExprEnd as u8,
        ];
        let mut code_b: [u8; 12] = [
            kExprI32Const as u8,
            ((8i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
            kGCPrefix as u8,
            kExprStructNew as u8,
            ToByte(0),
            kExprGlobalSet as u8,
            1,
            kExprEnd as u8,
        ];
        let mut result = rt::room!(WasmTracingTestResult);
        WasmTracingTest::RunTracingDiffTest(
            &raw mut result,
            this as *mut WasmTracingTest,
            base_VectorOf_T_256_260ef::<u8, 12>(&raw mut code_a).to_Vector_const_u8_u8(),
            base_VectorOf_T_256_260ef::<u8, 12>(&raw mut code_b).to_Vector_const_u8_u8(),
        );
        let _result = rt::guard(&raw mut result);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.rerun_with_tracing),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        288,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.rerun_with_tracing".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(<basic_string<i8>>::__Cr_empty_const_672c8(
                    &raw const result.memory_trace,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        289,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.memory_trace.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_9, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_9.p(), {
                    HasSubstr::<33>(t_10.p(), c"Traces are identical (1 entries)".as_ptr() as *const [i8; 33]);
                    t_10.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_9.live(), c"result.global_trace".as_ptr(), &raw const result.global_trace);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_15, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_14, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_14.p(), {
                    HasSubstr::<54>(
                        t_15.p(),
                        c"liftoff  func     0:0x5e   global.set 1 val: (ref 32)".as_ptr() as *const [i8; 54],
                    );
                    t_15.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_14.live(), c"result.global_trace".as_ptr(), &raw const result.global_trace);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        294,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmTracingTest::ctor(this as *mut WasmTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmTracingTest_TestTracingGlobalRefValueDiff_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmTracingTest_TestTracingGlobalRefValueDiff_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmTracingTest_TestTracingGlobalRefValueDiff_Test_test_info_() {
    *WasmTracingTest_TestTracingGlobalRefValueDiff_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f064);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestTracingGlobalRefValueDiff".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmTracingTest(),
            SuiteApiResolver::<WasmTracingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                275,
            ),
            SuiteApiResolver::<WasmTracingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                275,
            ),
            unique_ptr_f064::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmTracingTest_TestTracingGlobalRefValueDiff_Test>>(
                    TestFactoryImpl::<WasmTracingTest_TestTracingGlobalRefValueDiff_Test>::internal_new_35920(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTracingTest_TestTracingGlobalRefValueDiff_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmTracingTest::dtor(this as *mut WasmTracingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest_TestTracingManyMismatches_Test {
    pub base: WasmTracingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracingTest_TestTracingManyMismatches_Test_vtable {
    pub destroy: unsafe fn(*mut WasmTracingTest_TestTracingManyMismatches_Test),
    pub delete: unsafe fn(*mut WasmTracingTest_TestTracingManyMismatches_Test),
    pub SetUp: unsafe fn(*mut WasmTracingTest_TestTracingManyMismatches_Test),
    pub TearDown: unsafe fn(*mut WasmTracingTest_TestTracingManyMismatches_Test),
    pub TestBody: unsafe fn(*mut WasmTracingTest_TestTracingManyMismatches_Test),
    pub Setup:
        unsafe fn(*mut WasmTracingTest_TestTracingManyMismatches_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmTracingTest_TestTracingManyMismatches_Test_VTABLE: rt::Const<(
    rt::VTable<WasmTracingTest_TestTracingManyMismatches_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTracingTest_TestTracingManyMismatches_Test_vtable {
        destroy: WasmTracingTest_TestTracingManyMismatches_Test::dtor,
        delete: |p0| unsafe {
            WasmTracingTest_TestTracingManyMismatches_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmTracingTest_TestTracingManyMismatches_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmTracingTest_TestTracingManyMismatches_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // if i == 100, break
        // if i >= 5 && i <= 40, store 0, if i >= 70, store 1, else store i
        let mut code_a: [u8; 115] = [
            kExprLoop as u8,
            kVoidCode,
            kExprLocalGet as u8,
            0,
            kExprI32Const as u8,
            ((100i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((100i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((100i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((100i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((100i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32Eq as u8,
            kExprBrIf as u8,
            1,
            kExprLocalGet as u8,
            0,
            kExprI32Const as u8,
            ((5i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((5i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((5i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((5i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((5i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32LeU as u8,
            kExprIf as u8,
            kVoidCode,
            kExprI32Const as u8,
            ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprLocalGet as u8,
            0,
            LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
            0,
            0,
            kExprElse as u8,
            kExprLocalGet as u8,
            0,
            kExprI32Const as u8,
            ((40i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((40i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((40i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((40i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((40i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32LeU as u8,
            kExprIf as u8,
            kVoidCode,
            kExprI32Const as u8,
            ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32Const as u8,
            ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
            0,
            0,
            kExprElse as u8,
            kExprLocalGet as u8,
            0,
            kExprI32Const as u8,
            ((70i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((70i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((70i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((70i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((70i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32GeU as u8,
            kExprIf as u8,
            kVoidCode,
            kExprI32Const as u8,
            ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32Const as u8,
            ((1i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((1i32 >> 28) & ((1 << 7) - 1)) as u8,
            LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
            0,
            0,
            kExprElse as u8,
            kExprI32Const as u8,
            ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprLocalGet as u8,
            0,
            LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
            0,
            0,
            kExprEnd as u8,
            kExprEnd as u8,
            kExprEnd as u8,
            kExprLocalGet as u8,
            0,
            kExprI32Const as u8,
            1,
            kExprI32Add as u8,
            kExprLocalSet as u8,
            0,
            kExprBr as u8,
            0,
            kExprEnd as u8,
            kExprEnd as u8,
        ];
        // if i == 100, break
        // if i >= 5 && i <= 40, store 2, if i >= 70, store 3, else store i
        let mut code_b: [u8; 115] = [
            kExprLoop as u8,
            kVoidCode,
            kExprLocalGet as u8,
            0,
            kExprI32Const as u8,
            ((100i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((100i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((100i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((100i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((100i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32Eq as u8,
            kExprBrIf as u8,
            1,
            kExprLocalGet as u8,
            0,
            kExprI32Const as u8,
            ((5i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((5i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((5i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((5i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((5i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32LeU as u8,
            kExprIf as u8,
            kVoidCode,
            kExprI32Const as u8,
            ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprLocalGet as u8,
            0,
            LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
            0,
            0,
            kExprElse as u8,
            kExprLocalGet as u8,
            0,
            kExprI32Const as u8,
            ((40i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((40i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((40i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((40i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((40i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32LeU as u8,
            kExprIf as u8,
            kVoidCode,
            kExprI32Const as u8,
            ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32Const as u8,
            ((2i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((2i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((2i32 >> 28) & ((1 << 7) - 1)) as u8,
            LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
            0,
            0,
            kExprElse as u8,
            kExprLocalGet as u8,
            0,
            kExprI32Const as u8,
            ((70i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((70i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((70i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((70i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((70i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32GeU as u8,
            kExprIf as u8,
            kVoidCode,
            kExprI32Const as u8,
            ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprI32Const as u8,
            ((3i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((3i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((3i32 >> 28) & ((1 << 7) - 1)) as u8,
            LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
            0,
            0,
            kExprElse as u8,
            kExprI32Const as u8,
            ((0i32 & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            kExprLocalGet as u8,
            0,
            LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
            0,
            0,
            kExprEnd as u8,
            kExprEnd as u8,
            kExprEnd as u8,
            kExprLocalGet as u8,
            0,
            kExprI32Const as u8,
            1,
            kExprI32Add as u8,
            kExprLocalSet as u8,
            0,
            kExprBr as u8,
            0,
            kExprEnd as u8,
            kExprEnd as u8,
        ];
        let mut result = rt::room!(WasmTracingTestResult);
        WasmTracingTest::RunTracingDiffTest(
            &raw mut result,
            this as *mut WasmTracingTest,
            base_VectorOf_T_256_260ef::<u8, 115>(&raw mut code_a).to_Vector_const_u8_u8(),
            base_VectorOf_T_256_260ef::<u8, 115>(&raw mut code_b).to_Vector_const_u8_u8(),
        );
        let _result = rt::guard(&raw mut result);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.rerun_with_tracing),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        349,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.rerun_with_tracing".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(<basic_string<i8>>::__Cr_empty_const_672c8(
                    &raw const result.global_trace,
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.global_trace.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_9, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_9.p(), {
                    HasSubstr::<36>(t_10.p(), c"Found 65 mismatches in 100 entries.".as_ptr() as *const [i8; 36]);
                    t_10.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_9.live(), c"result.memory_trace".as_ptr(), &raw const result.memory_trace);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        352,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_15, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_14, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_14.p(), {
                    HasSubstr::<44>(
                        t_15.p(),
                        c"Context around the first mismatch at line 7".as_ptr() as *const [i8; 44],
                    );
                    t_15.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_14.live(), c"result.memory_trace".as_ptr(), &raw const result.memory_trace);
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        354,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_20, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_19, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_19.p(), {
                    HasSubstr::<106>(t_20.p(), c"Match    at line 6: liftoff  func     0:0x75   mem 0 i32.store    to   0000000000000000 val:  i32:5 / 0x5".as_ptr() as *const [i8; 106]);
                    t_20.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_19.live(), c"result.memory_trace".as_ptr(), &raw const result.memory_trace);
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_25, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_24, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_24.p(), {
                    HasSubstr::<26>(t_25.p(), c"[...]\nMismatch at line 71".as_ptr() as *const [i8; 26]);
                    t_25.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_24.live(), c"result.memory_trace".as_ptr(), &raw const result.memory_trace);
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_30, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_29, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_29.p(), {
                    HasSubstr::<35>(t_30.p(), c"[... 15 more mismatches not shown]".as_ptr() as *const [i8; 35]);
                    t_30.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_29.live(), c"result.memory_trace".as_ptr(), &raw const result.memory_trace);
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                        363,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmTracingTest::ctor(this as *mut WasmTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmTracingTest_TestTracingManyMismatches_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmTracingTest_TestTracingManyMismatches_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmTracingTest_TestTracingManyMismatches_Test_test_info_() {
    *WasmTracingTest_TestTracingManyMismatches_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e819);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestTracingManyMismatches".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmTracingTest(),
            SuiteApiResolver::<WasmTracingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                297,
            ),
            SuiteApiResolver::<WasmTracingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-tracing-unittest.cc".as_ptr(),
                297,
            ),
            unique_ptr_e819::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmTracingTest_TestTracingManyMismatches_Test>>(
                    TestFactoryImpl::<WasmTracingTest_TestTracingManyMismatches_Test>::internal_new_bff9e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmTracingTest_TestTracingManyMismatches_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmTracingTest::dtor(this as *mut WasmTracingTest); }
}
