// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/basic-block-calculator-unittest.cc

use crate::include::v8_metrics::Recorder_ContextId;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, shared_ptr};
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_9ac1};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_JsType, vector_ValueType, vector_WasmCodeRange, vector_WasmFunction};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::{UniqueArray, UniqueCopyOf_ZoneBuffer};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::signature::{
    FixedSizeSignature_ValueType_1, FixedSizeSignature_ValueType_1_3, Signature, internal_FixedSizeSignature_bf14f,
};
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::wasm::basic_block_calculator::BasicBlockCalculator;
use crate::src::wasm::compilation_environment::{CompilationEnv, WireBytesStorage};
use crate::src::wasm::module_compiler::CompileToNativeModule;
use crate::src::wasm::module_decoder::DecodeWasmModule;
use crate::src::wasm::pgo::ProfileInformation;
use crate::src::wasm::struct_types::ArrayType;
use crate::src::wasm::value_type::{ValueType, kNoSuperType, kWasmF64, kWasmI32};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{kCatch, kI32Code, kVoidCode};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmModule, WireBytesRef};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_opcodes::{
    kExprBlock, kExprBr, kExprBrIf, kExprBrOnNull, kExprBrTable, kExprCatch, kExprCatchAll, kExprDrop, kExprElse,
    kExprEnd, kExprF32Const, kExprF32Ne, kExprF64Add, kExprF64Const, kExprF64Div, kExprF64Mul, kExprF64Sub,
    kExprI32Add, kExprI32Const, kExprI32Eq, kExprI32Eqz, kExprI32Mul, kExprI32Ne, kExprI32Sub, kExprIf, kExprLocalGet,
    kExprLocalSet, kExprLocalTee, kExprLoop, kExprRefNull, kExprReturn, kExprThrow, kExprTry, kExprTryTable,
    kExprUnreachable,
};
use crate::src::wasm::wasm_result::{ErrorThrower, Result_};
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::ToByte_ModuleTypeIndex;
use crate::test_::unittests::copies::src::base::unique_array::UniqueCopyOf_UniqueArray_const_u8;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmBasicBlockCalculatorTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWireBytesStorage {
    pub base: WireBytesStorage,
    pub wire_bytes_: UniqueArray<u8, *const u8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWireBytesStorage_vtable {
    pub destroy: unsafe fn(*mut TestWireBytesStorage),
    pub delete: unsafe fn(*mut TestWireBytesStorage),
    pub GetCode: unsafe fn(*const TestWireBytesStorage, usize) -> base_Vector_d161b<u8>,
    pub GetModuleBytes: unsafe fn(*const TestWireBytesStorage) -> __Cr_optional_15d95<ModuleWireBytes>,
}

impl rt::Destroy for TestWireBytesStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestWireBytesStorage) { TestWireBytesStorage::dtor(this) }
}

pub static TestWireBytesStorage_VTABLE: rt::Const<(rt::VTable<TestWireBytesStorage_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWireBytesStorage_vtable {
            destroy: TestWireBytesStorage::dtor,
            delete: |p0| unsafe {
                TestWireBytesStorage::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCode: |p0, p1| unsafe { TestWireBytesStorage::GetCode(p0, rt::same_bytes(p1)) },
            GetModuleBytes: TestWireBytesStorage::GetModuleBytes,
        },
    },));

impl TestWireBytesStorage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UniqueArray::<u8, *const u8>::base_dtor_e54b7(&raw mut (*this).wire_bytes_);
        WireBytesStorage::dtor(this as *mut WireBytesStorage);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, wire_bytes: *mut UniqueArray<u8, *const u8>) {
        *(this as *mut WireBytesStorage) = WireBytesStorage::new();
        (*this).base.vptr = &raw const TestWireBytesStorage_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, UniqueArray<u8>);
            UniqueCopyOf_UniqueArray_const_u8(t_1.p(), wire_bytes);
            UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(&raw mut (*this).wire_bytes_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn GetCode(this: *const Self, ref_: WireBytesRef) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::base_new_T_59_857cb(
            UniqueArray::<u8, *const u8>::base_subspan_usize_usize_const_9dbaf(
                &raw const (*this).wire_bytes_,
                ref_.offset() as usize,
                ref_.length() as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn GetModuleBytes(this: *const Self) -> __Cr_optional_15d95<ModuleWireBytes> {
        __Cr_optional_15d95::<ModuleWireBytes>::new_span_const_u8_0(
            UniqueArray::<u8, *const u8>::base_as_span_const_38485(&raw const (*this).wire_bytes_),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBasicBlockCalculatorTest {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
    pub builder_: WasmModuleBuilder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBasicBlockCalculatorTest_vtable {
    pub destroy: unsafe fn(*mut WasmBasicBlockCalculatorTest),
    pub delete: unsafe fn(*mut WasmBasicBlockCalculatorTest),
    pub SetUp: unsafe fn(*mut WasmBasicBlockCalculatorTest),
    pub TearDown: unsafe fn(*mut WasmBasicBlockCalculatorTest),
    pub TestBody: unsafe fn(*mut WasmBasicBlockCalculatorTest),
    pub Setup: unsafe fn(*mut WasmBasicBlockCalculatorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBasicBlockCalculatorTest_VTABLE: rt::Const<(rt::VTable<WasmBasicBlockCalculatorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmBasicBlockCalculatorTest_vtable {
            destroy: WasmBasicBlockCalculatorTest::dtor,
            delete: |p0| unsafe {
                WasmBasicBlockCalculatorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmBasicBlockCalculatorTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WasmBasicBlockCalculatorTest_VTABLE.0.0.slots as *const rt::Table;
        WasmModuleBuilder::dtor(&raw mut (*this).builder_);
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) = &raw const WasmBasicBlockCalculatorTest_VTABLE.0.0.slots as *const rt::Table;
        WasmModuleBuilder::ctor(
            &raw mut (*this).builder_,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn CompileNativeModule(
        this: *mut Self,
        module_bytes: *mut UniqueArray<u8, *const u8>,
        detected_features: *mut WasmDetectedFeatures,
    ) -> shared_ptr<NativeModule> {
        rt::local!(result, Result_<shared_ptr<WasmModule>>);
        DecodeWasmModule(
            result,
            WasmEnabledFeatures::All(),
            base_Vector_d161b::<u8>::base_new_T_59_857cb(UniqueArray::<u8, *const u8>::base_as_span_const_38485(
                module_bytes,
            )),
            false,
            detected_features,
        );
        let _result = rt::guard(result);
        rt::check!(Result_::<shared_ptr<WasmModule>>::ok(result), V8_Fatal, c"result.ok()");
        rt::local!(thrower, ErrorThrower);
        ErrorThrower::ctor(
            thrower,
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
            rt::EMPTY.as_ptr(),
        );
        let _thrower = rt::guard(thrower);
        let kNoCompilationId: i32 = 0;
        let kNoProfileInformation: *mut ProfileInformation = std::ptr::null_mut::<ProfileInformation>();
        let mut native_module: shared_ptr<NativeModule> = {
            rt::temp!(t_1, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            CompileToNativeModule(
                WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                    this as *const WithInternalIsolateMixin<TestWithIsolate>,
                ),
                WasmEnabledFeatures::All(),
                *detected_features,
                {
                    CompileTimeImports::ctor(t_1.p());
                    t_1.live()
                },
                thrower,
                shared_ptr::<WasmModule, *const WasmModule>::__Cr_new_T_418_96f2b(
                    Result_::<shared_ptr<WasmModule>>::value(result),
                ),
                {
                    UniqueArray::<u8, *const u8>::base_ctor_T_79_54fb1(t_2.p(), module_bytes);
                    t_2.live()
                },
                kNoCompilationId,
                Recorder_ContextId::Empty(),
                kNoProfileInformation,
            )
        };
        let _native_module = rt::guard(&raw mut native_module);
        rt::check!(!ErrorThrower::error(thrower), V8_Fatal, c"!thrower.error()");
        rt::check!(
            !__Cr_op_eq_T_mutrtcvoid_1005_5d793::<NativeModule>(native_module, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(native_module) != nullptr"
        );
        core::mem::forget(_native_module);
        native_module
    }

    #[inline]
    pub unsafe fn DoCoverageResultsMatchExpectations(
        this: *mut Self,
        result: base_Vector_d161b<WasmCodeRange>,
        expectation: *const vector_WasmCodeRange,
    ) -> bool {
        if result.size() != vector_WasmCodeRange::size(expectation) {
            return false;
        }
        for i in 0..result.size() {
            if (*result.op_index(i)).start != (*vector_WasmCodeRange::op_index_const(expectation, i)).start
                || (*result.op_index(i)).end != (*vector_WasmCodeRange::op_index_const(expectation, i)).end
            {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn TestFunction(
        this: *mut Self,
        sig: *const Signature<ValueType>,
        code_bytes: *const vector_JsType,
        expectations: *const vector_WasmCodeRange,
        locals: *mut vector_ValueType,
    ) {
        let func_index = WasmModuleBuilder::NumDeclaredFunctions(&raw mut (*this).builder_);
        let func_builder = WasmModuleBuilder::AddFunction(&raw mut (*this).builder_, sig);
        for local_type in
            rt::values(vector_ValueType::begin_const(locals).__i_, vector_ValueType::end_const(locals).__i_)
        {
            WasmFunctionBuilder::AddLocal(func_builder, local_type);
        }
        WasmFunctionBuilder::EmitCode_u8_ptr(
            func_builder,
            vector_JsType::data_const(code_bytes),
            vector_JsType::size(code_bytes) as u32,
        );
        WasmFunctionBuilder::Emit(func_builder, kExprEnd);
        let mut buffer = ZoneBuffer::new(
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            ZoneBuffer::kInitialSize,
        );
        WasmModuleBuilder::WriteTo(&raw const (*this).builder_, &raw mut buffer);
        rt::local!(bytes, UniqueArray<u8, *const u8>);
        {
            rt::temp!(t_1, UniqueArray<u8>);
            UniqueCopyOf_ZoneBuffer(t_1.p(), &raw const buffer);
            UniqueArray::<u8, *const u8>::base_ctor_T_79_7626b(bytes, t_1.live());
        }
        let _bytes = rt::guard(bytes);
        rt::local!(wire_bytes_storage, TestWireBytesStorage);
        TestWireBytesStorage::ctor(wire_bytes_storage, bytes);
        let _wire_bytes_storage = rt::guard(wire_bytes_storage);
        let mut detected_features = WasmDetectedFeatures::new();
        let mut native_module = Self::CompileNativeModule(this, bytes, &raw mut detected_features);
        let _native_module = rt::guard(&raw mut native_module);
        let mut env = CompilationEnv::ForModule(native_module.get());
        let _env = rt::guard(&raw mut env);
        let func = vector_WasmFunction::op_index_const(&raw const (*env.module).functions, func_index as usize);
        let code = TestWireBytesStorage::GetCode(wire_bytes_storage, (*func).code);
        let mut basic_block_calculator = BasicBlockCalculator::new(
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            code,
        );
        BasicBlockCalculator::ComputeBasicBlocks(&raw mut basic_block_calculator);
        let code_ranges = BasicBlockCalculator::GetCodeRanges(&raw const basic_block_calculator);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Self::DoCoverageResultsMatchExpectations(
                    this,
                    code_ranges,
                    expectations,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/basic-block-calculator-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        110,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoCoverageResultsMatchExpectations(code_ranges, expectations)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test {
    pub base: WasmBasicBlockCalculatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test_vtable {
    pub destroy: unsafe fn(*mut WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test),
    pub delete: unsafe fn(*mut WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test),
    pub SetUp: unsafe fn(*mut WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test),
    pub TearDown: unsafe fn(*mut WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test),
    pub TestBody: unsafe fn(*mut WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test),
    pub Setup: unsafe fn(
        *mut WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test_VTABLE: rt::Const<(
    rt::VTable<WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test_vtable {
        destroy: WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test::dtor,
        delete: |p0| unsafe {
            WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).wasm_allow_mixed_eh_for_testing, true);
        let sigs = rt::room!(TestSignatures);
        // Test with simple Wasm code.
        // -----------------------------
        //  func([]->[i32])
        //    ...wasmI32Const(42), // 1
        //    ...wasmI32Const(11), // 3
        //    kExprI32Add,         // 5
        //  kExprEnd               // 6
        // -----------------------------
        {
            let mut t_3 = rt::room!([u8; 5]);
            rt::temp!(t_1, vector_JsType);
            let mut t_4 = rt::room!([WasmCodeRange; 1]);
            rt::temp!(t_2, vector_WasmCodeRange);
            rt::temp!(t_5, vector_ValueType);
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_v(),
                {
                    vector_JsType::__Cr_ctor_T_25fe7(
                        t_1.p(),
                        initializer_list::<u8> {
                            __begin_: {
                                t_3 = [
                                    kExprI32Const as u8,
                                    42 & (1u8 << 7).wrapping_sub(1),
                                    kExprI32Const as u8,
                                    11 & (1u8 << 7).wrapping_sub(1),
                                    kExprI32Add as u8,
                                ];
                                &raw const t_3
                            } as *const u8,
                            __size_: 5,
                        },
                    );
                    t_1.live()
                },
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_2.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_4 = [WasmCodeRange::new_i32(0, 6)];
                                &raw const t_4
                            } as *const WasmCodeRange,
                            __size_: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    *t_5.p() = vector_ValueType::new();
                    t_5.live()
                },
            );
        }
        // Test with unreachable code.
        // -----------------------------
        //  func([]->[i32])
        //    kExprUnreachable,    // 1
        // -----------------------------
        //    ...wasmI32Const(42), // 2
        //    ...wasmI32Const(11), // 4
        //    kExprI32Add,         // 6
        //  kExprEnd               // 7
        // -----------------------------
        {
            let mut t_8 = rt::room!([u8; 6]);
            rt::temp!(t_6, vector_JsType);
            let mut t_9 = rt::room!([WasmCodeRange; 2]);
            rt::temp!(t_7, vector_WasmCodeRange);
            rt::temp!(t_10, vector_ValueType);
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_v(),
                {
                    vector_JsType::__Cr_ctor_T_25fe7(
                        t_6.p(),
                        initializer_list::<u8> {
                            __begin_: {
                                t_8 = [
                                    kExprUnreachable as u8,
                                    kExprI32Const as u8,
                                    42 & (1u8 << 7).wrapping_sub(1),
                                    kExprI32Const as u8,
                                    11 & (1u8 << 7).wrapping_sub(1),
                                    kExprI32Add as u8,
                                ];
                                &raw const t_8
                            } as *const u8,
                            __size_: 6,
                        },
                    );
                    t_6.live()
                },
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_7.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_9 = [WasmCodeRange::new_i32(0, 1), WasmCodeRange::new_i32(2, 7)];
                                &raw const t_9
                            } as *const WasmCodeRange,
                            __size_: 2,
                        },
                    );
                    t_7.live()
                },
                {
                    *t_10.p() = vector_ValueType::new();
                    t_10.live()
                },
            );
        }
        // Test with br_if and return.
        // -----------------------------------
        //  func([i32]->[i32])
        //    kExprBlock, kWasmVoid,    //  1
        //      kExprLocalGet, 0,       //  3
        //      kExprBrIf, 0,           //  5
        // -----------------------------------
        //      ...wasmI32Const(1),     //  7
        //      kExprReturn,            //  9
        // -----------------------------------
        //    kExprEnd,                 // 10
        // -----------------------------------
        //    ...wasmI32Const(0),       // 11
        //  kExprEnd                    // 13
        // -----------------------------------
        {
            let mut t_13 = rt::room!([u8; 12]);
            rt::temp!(t_11, vector_JsType);
            let mut t_14 = rt::room!([WasmCodeRange; 4]);
            rt::temp!(t_12, vector_WasmCodeRange);
            rt::temp!(t_15, vector_ValueType);
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    vector_JsType::__Cr_ctor_T_25fe7(
                        t_11.p(),
                        initializer_list::<u8> {
                            __begin_: {
                                t_13 = [
                                    kExprBlock as u8,
                                    kVoidCode,
                                    kExprLocalGet as u8,
                                    0,
                                    kExprBrIf as u8,
                                    0,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprReturn as u8,
                                    kExprEnd as u8,
                                    kExprI32Const as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                ];
                                &raw const t_13
                            } as *const u8,
                            __size_: 12,
                        },
                    );
                    t_11.live()
                },
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_12.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_14 = [
                                    WasmCodeRange::new_i32(0, 6),
                                    WasmCodeRange::new_i32(7, 9),
                                    WasmCodeRange::new_i32(10, 10),
                                    WasmCodeRange::new_i32(11, 13),
                                ];
                                &raw const t_14
                            } as *const WasmCodeRange,
                            __size_: 4,
                        },
                    );
                    t_12.live()
                },
                {
                    *t_15.p() = vector_ValueType::new();
                    t_15.live()
                },
            );
        }
        // Test with if/end.
        // -----------------------------------
        //  func([i32]->[i32])
        //    kExprLocalGet, 0,         //  1
        //    kExprIf, kWasmVoid,       //  3
        // -----------------------------------
        //      ...wasmI32Const(0),     //  5
        //      kExprReturn,            //  7
        // -----------------------------------
        //    kExprEnd,                 //  8
        // -----------------------------------
        //    ...wasmI32Const(1),       //  9
        //  kExprEnd                    // 11
        // -----------------------------------
        {
            let mut t_18 = rt::room!([u8; 10]);
            rt::temp!(t_16, vector_JsType);
            let mut t_19 = rt::room!([WasmCodeRange; 4]);
            rt::temp!(t_17, vector_WasmCodeRange);
            rt::temp!(t_20, vector_ValueType);
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    vector_JsType::__Cr_ctor_T_25fe7(
                        t_16.p(),
                        initializer_list::<u8> {
                            __begin_: {
                                t_18 = [
                                    kExprLocalGet as u8,
                                    0,
                                    kExprIf as u8,
                                    kVoidCode,
                                    kExprI32Const as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                    kExprReturn as u8,
                                    kExprEnd as u8,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                ];
                                &raw const t_18
                            } as *const u8,
                            __size_: 10,
                        },
                    );
                    t_16.live()
                },
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_17.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_19 = [
                                    WasmCodeRange::new_i32(0, 4),
                                    WasmCodeRange::new_i32(5, 7),
                                    WasmCodeRange::new_i32(8, 8),
                                    WasmCodeRange::new_i32(9, 11),
                                ];
                                &raw const t_19
                            } as *const WasmCodeRange,
                            __size_: 4,
                        },
                    );
                    t_17.live()
                },
                {
                    *t_20.p() = vector_ValueType::new();
                    t_20.live()
                },
            );
        }
        // Test with if/else/end.
        // -----------------------------------
        //  func([i32]->[i32])
        //    kExprLocalGet, 0,         //  1
        //    kExprIf, kWasmVoid,       //  3
        // -----------------------------------
        //      ...wasmI32Const(0),     //  5
        //      kExprReturn,            //  7
        // -----------------------------------
        //    kExprElse,                //  8
        // -----------------------------------
        //    ...wasmI32Const(1),       //  9
        //      kExprReturn,            // 11
        // -----------------------------------
        //    kExprEnd,                 // 12
        // -----------------------------------
        //    ...wasmI32Const(-1),      // 13
        //  kExprEnd                    // 19
        // -----------------------------------
        {
            let mut t_23 = rt::room!([u8; 18]);
            rt::temp!(t_21, vector_JsType);
            let mut t_24 = rt::room!([WasmCodeRange; 6]);
            rt::temp!(t_22, vector_WasmCodeRange);
            rt::temp!(t_25, vector_ValueType);
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    vector_JsType::__Cr_ctor_T_25fe7(
                        t_21.p(),
                        initializer_list::<u8> {
                            __begin_: {
                                t_23 = [
                                    kExprLocalGet as u8,
                                    0,
                                    kExprIf as u8,
                                    kVoidCode,
                                    kExprI32Const as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                    kExprReturn as u8,
                                    kExprElse as u8,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprReturn as u8,
                                    kExprEnd as u8,
                                    kExprI32Const as u8,
                                    (255 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                                    (((-1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                                    (((-1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                                    (((-1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                                    ((-1i32 >> 28) & ((1 << 7) - 1)) as u8,
                                ];
                                &raw const t_23
                            } as *const u8,
                            __size_: 18,
                        },
                    );
                    t_21.live()
                },
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_22.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_24 = [
                                    WasmCodeRange::new_i32(0, 4),
                                    WasmCodeRange::new_i32(5, 7),
                                    WasmCodeRange::new_i32(8, 8),
                                    WasmCodeRange::new_i32(9, 11),
                                    WasmCodeRange::new_i32(12, 12),
                                    WasmCodeRange::new_i32(13, 19),
                                ];
                                &raw const t_24
                            } as *const WasmCodeRange,
                            __size_: 6,
                        },
                    );
                    t_22.live()
                },
                {
                    *t_25.p() = vector_ValueType::new();
                    t_25.live()
                },
            );
        }
        // Test with if/else/end with branch.
        // -----------------------------------
        //  func([i32]->[i32])
        //    kExprLocalGet, 0,         //  1
        //    kExprIf, kWasmVoid,       //  3
        // -----------------------------------
        //      kExprBr, 0,             //  5
        // -----------------------------------
        //    kExprElse,                //  7
        // -----------------------------------
        //    ...wasmI32Const(1),       //  8
        //      kExprReturn,            // 10
        // -----------------------------------
        //    kExprEnd,                 // 11
        // -----------------------------------
        //    ...wasmI32Const(0),       // 12
        //  kExprEnd                    // 14
        // -----------------------------------
        {
            let mut t_28 = rt::room!([u8; 13]);
            rt::temp!(t_26, vector_JsType);
            let mut t_29 = rt::room!([WasmCodeRange; 6]);
            rt::temp!(t_27, vector_WasmCodeRange);
            rt::temp!(t_30, vector_ValueType);
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    vector_JsType::__Cr_ctor_T_25fe7(
                        t_26.p(),
                        initializer_list::<u8> {
                            __begin_: {
                                t_28 = [
                                    kExprLocalGet as u8,
                                    0,
                                    kExprIf as u8,
                                    kVoidCode,
                                    kExprBr as u8,
                                    0,
                                    kExprElse as u8,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprReturn as u8,
                                    kExprEnd as u8,
                                    kExprI32Const as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                ];
                                &raw const t_28
                            } as *const u8,
                            __size_: 13,
                        },
                    );
                    t_26.live()
                },
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_27.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_29 = [
                                    WasmCodeRange::new_i32(0, 4),
                                    WasmCodeRange::new_i32(5, 6),
                                    WasmCodeRange::new_i32(7, 7),
                                    WasmCodeRange::new_i32(8, 10),
                                    WasmCodeRange::new_i32(11, 11),
                                    WasmCodeRange::new_i32(12, 14),
                                ];
                                &raw const t_29
                            } as *const WasmCodeRange,
                            __size_: 6,
                        },
                    );
                    t_27.live()
                },
                {
                    *t_30.p() = vector_ValueType::new();
                    t_30.live()
                },
            );
        }
        // Test with if/else/end without branches.
        // -----------------------------------
        //  func([i32]->[i32])
        //    kExprLocalGet, 0,         //  1
        //    kExprIf, kWasmVoid,       //  3
        // -----------------------------------
        //      ...wasmI32Const(0),     //  5
        //    kExprElse,                //  7
        // -----------------------------------
        //      ...wasmI32Const(1),     //  8
        //    kExprEnd,                 // 10
        // -----------------------------------
        //  kExprEnd                    // 11
        // -----------------------------------
        {
            let mut t_33 = rt::room!([u8; 10]);
            rt::temp!(t_31, vector_JsType);
            let mut t_34 = rt::room!([WasmCodeRange; 4]);
            rt::temp!(t_32, vector_WasmCodeRange);
            rt::temp!(t_35, vector_ValueType);
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    vector_JsType::__Cr_ctor_T_25fe7(
                        t_31.p(),
                        initializer_list::<u8> {
                            __begin_: {
                                t_33 = [
                                    kExprLocalGet as u8,
                                    0,
                                    kExprIf as u8,
                                    kI32Code,
                                    kExprI32Const as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                    kExprElse as u8,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprEnd as u8,
                                ];
                                &raw const t_33
                            } as *const u8,
                            __size_: 10,
                        },
                    );
                    t_31.live()
                },
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_32.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_34 = [
                                    WasmCodeRange::new_i32(0, 4),
                                    WasmCodeRange::new_i32(5, 7),
                                    WasmCodeRange::new_i32(8, 10),
                                    WasmCodeRange::new_i32(11, 11),
                                ];
                                &raw const t_34
                            } as *const WasmCodeRange,
                            __size_: 4,
                        },
                    );
                    t_32.live()
                },
                {
                    *t_35.p() = vector_ValueType::new();
                    t_35.live()
                },
            );
        }
        // Test with br_table.
        // ---------------------------------------------------
        //  func([i32]->[i32])
        //    kExprBlock, kWasmVoid,                    //  1
        //      kExprBlock, kWasmVoid,                  //  3
        //        kExprBlock, kWasmVoid,                //  5
        //          kExprBlock, kWasmVoid,              //  7
        //            kExprBlock, kWasmVoid,            //  9
        //              kExprLocalGet, 0,               // 11
        //              kExprBrTable, 4, 0, 1, 2, 3, 4, // 13
        // ---------------------------------------------------
        //            kExprEnd,                         // 20
        // ---------------------------------------------------
        //            kExprLocalGet, 1,                 // 21
        //            kExprLocalGet, 2,                 // 23
        //            kExprF64Add,                      // 25
        //            kExprReturn,                      // 26
        // ---------------------------------------------------
        //          kExprEnd,                           // 27
        // ---------------------------------------------------
        //          kExprLocalGet, 1,                   // 28
        //          kExprLocalGet, 2,                   // 30
        //          kExprF64Sub,                        // 32
        //          kExprReturn,                        // 33
        // ---------------------------------------------------
        //       kExprEnd,                              // 34
        // ---------------------------------------------------
        //        kExprLocalGet, 1,                     // 35
        //        kExprLocalGet, 2,                     // 37
        //        kExprF64Mul,                          // 39
        //        kExprReturn,                          // 40
        // ---------------------------------------------------
        //      kExprEnd,                               // 41
        // ---------------------------------------------------
        //      kExprLocalGet, 1,                       // 42
        //      kExprLocalGet, 2,                       // 44
        //      kExprF64Div,                            // 46
        //      kExprReturn,                            // 47
        // ---------------------------------------------------
        //    kExprEnd,                                 // 48
        // ---------------------------------------------------
        //    ...wasmF64Const(.0),                      // 49
        //  kExprEnd                                    // 58
        // ---------------------------------------------------
        if WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test_TestBody_d_idd_sig_guard.begin() {
            {
                let mut t_36 = rt::room!(FixedSizeSignature_ValueType_1);
                internal_FixedSizeSignature_bf14f::<ValueType>::Returns_IndependentValueType(&raw mut t_36, kWasmF64);
                FixedSizeSignature_ValueType_1::Params_3008(
                    WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test_TestBody_d_idd_sig.p(),
                    &raw mut t_36,
                    kWasmI32,
                    kWasmF64,
                    kWasmF64,
                );
            }
            WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test_TestBody_d_idd_sig_guard.end();
        }
        {
            let t_39: f64 = 0.0;
            let t_40: f64 = 0.0;
            let t_41: f64 = 0.0;
            let t_42: f64 = 0.0;
            let t_43: f64 = 0.0;
            let t_44: f64 = 0.0;
            let t_45: f64 = 0.0;
            let t_46: f64 = 0.0;
            let mut t_47 = rt::room!([u8; 57]);
            rt::temp!(t_37, vector_JsType);
            let mut t_48 = rt::room!([WasmCodeRange; 11]);
            rt::temp!(t_38, vector_WasmCodeRange);
            rt::temp!(t_49, vector_ValueType);
            vector_JsType::__Cr_ctor_T_25fe7(
                t_37.p(),
                initializer_list::<u8> {
                    __begin_: {
                        t_47 = [
                            kExprBlock as u8,
                            kVoidCode,
                            kExprBlock as u8,
                            kVoidCode,
                            kExprBlock as u8,
                            kVoidCode,
                            kExprBlock as u8,
                            kVoidCode,
                            kExprBlock as u8,
                            kVoidCode,
                            kExprLocalGet as u8,
                            0,
                            kExprBrTable as u8,
                            4,
                            0,
                            1,
                            2,
                            3,
                            4,
                            kExprEnd as u8,
                            kExprLocalGet as u8,
                            1,
                            kExprLocalGet as u8,
                            2,
                            kExprF64Add as u8,
                            kExprReturn as u8,
                            kExprEnd as u8,
                            kExprLocalGet as u8,
                            1,
                            kExprLocalGet as u8,
                            2,
                            kExprF64Sub as u8,
                            kExprReturn as u8,
                            kExprEnd as u8,
                            kExprLocalGet as u8,
                            1,
                            kExprLocalGet as u8,
                            2,
                            kExprF64Mul as u8,
                            kExprReturn as u8,
                            kExprEnd as u8,
                            kExprLocalGet as u8,
                            1,
                            kExprLocalGet as u8,
                            2,
                            kExprF64Div as u8,
                            kExprReturn as u8,
                            kExprEnd as u8,
                            kExprF64Const as u8,
                            base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const t_39) as u8,
                            (base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const t_40) >> 8) as u8,
                            (base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const t_41) >> 16) as u8,
                            (base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const t_42) >> 24) as u8,
                            (base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const t_43) >> 32) as u8,
                            (base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const t_44) >> 40) as u8,
                            (base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const t_45) >> 48) as u8,
                            (base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const t_46) >> 56) as u8,
                        ];
                        &raw const t_47
                    } as *const u8,
                    __size_: 57,
                },
            );
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test_TestBody_d_idd_sig.p()
                    as *const Signature<ValueType>,
                t_37.live(),
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_38.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_48 = [
                                    WasmCodeRange::new_i32(0, 19),
                                    WasmCodeRange::new_i32(20, 20),
                                    WasmCodeRange::new_i32(21, 26),
                                    WasmCodeRange::new_i32(27, 27),
                                    WasmCodeRange::new_i32(28, 33),
                                    WasmCodeRange::new_i32(34, 34),
                                    WasmCodeRange::new_i32(35, 40),
                                    WasmCodeRange::new_i32(41, 41),
                                    WasmCodeRange::new_i32(42, 47),
                                    WasmCodeRange::new_i32(48, 48),
                                    WasmCodeRange::new_i32(49, 58),
                                ];
                                &raw const t_48
                            } as *const WasmCodeRange,
                            __size_: 11,
                        },
                    );
                    t_38.live()
                },
                {
                    *t_49.p() = vector_ValueType::new();
                    t_49.live()
                },
            );
        }
        // Test with loop.
        // -----------------------------------
        //  func([i32]->[i32])
        //    ...wasmI32Const(1),         //  3
        //    kExprLocalSet, 1,           //  5
        //    kExprBlock, kWasmVoid,      //  7
        // -------------------------------------
        //      kExprLoop, kWasmVoid,     //  9
        //        kExprLocalGet, 0,       // 11
        //        ...wasmI32Const(0),     // 13
        //        kExprI32Eq,             // 15
        //        kExprBrIf, 1,           // 16
        // -------------------------------------
        //        kExprLocalGet, 1,       // 18
        //        kExprLocalGet, 0,       // 20
        //        kExprI32Mul,            // 22
        //        kExprLocalSet, 1,       // 23
        //        kExprLocalGet, 0,       // 25
        //        ...wasmI32Const(1),     // 27
        //        kExprI32Sub,            // 29
        //        kExprLocalSet, 0,       // 30
        //        kExprBr, 0,             // 32
        // -------------------------------------
        //     kExprEnd,                  // 34
        // -------------------------------------
        //   kExprEnd,                    // 35
        // -------------------------------------
        //   kExprLocalGet, 1,            // 36
        //  kExprEnd                      // 38
        // -------------------------------------
        {
            let mut t_53 = rt::room!([u8; 35]);
            rt::temp!(t_50, vector_JsType);
            let mut t_54 = rt::room!([WasmCodeRange; 6]);
            rt::temp!(t_51, vector_WasmCodeRange);
            let mut t_55 = rt::room!([ValueType; 1]);
            rt::temp!(t_52, vector_ValueType);
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    vector_JsType::__Cr_ctor_T_25fe7(
                        t_50.p(),
                        initializer_list::<u8> {
                            __begin_: {
                                t_53 = [
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprLocalSet as u8,
                                    1,
                                    kExprBlock as u8,
                                    kVoidCode,
                                    kExprLoop as u8,
                                    kVoidCode,
                                    kExprLocalGet as u8,
                                    0,
                                    kExprI32Const as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                    kExprI32Eq as u8,
                                    kExprBrIf as u8,
                                    1,
                                    kExprLocalGet as u8,
                                    1,
                                    kExprLocalGet as u8,
                                    0,
                                    kExprI32Mul as u8,
                                    kExprLocalSet as u8,
                                    1,
                                    kExprLocalGet as u8,
                                    0,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprI32Sub as u8,
                                    kExprLocalSet as u8,
                                    0,
                                    kExprBr as u8,
                                    0,
                                    kExprEnd as u8,
                                    kExprEnd as u8,
                                    kExprLocalGet as u8,
                                    1,
                                ];
                                &raw const t_53
                            } as *const u8,
                            __size_: 35,
                        },
                    );
                    t_50.live()
                },
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_51.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_54 = [
                                    WasmCodeRange::new_i32(0, 8),
                                    WasmCodeRange::new_i32(9, 17),
                                    WasmCodeRange::new_i32(18, 33),
                                    WasmCodeRange::new_i32(34, 34),
                                    WasmCodeRange::new_i32(35, 35),
                                    WasmCodeRange::new_i32(36, 38),
                                ];
                                &raw const t_54
                            } as *const WasmCodeRange,
                            __size_: 6,
                        },
                    );
                    t_51.live()
                },
                {
                    vector_ValueType::__Cr_ctor_T_494ed(
                        t_52.p(),
                        initializer_list::<ValueType> {
                            __begin_: {
                                t_55 = [kWasmI32.to_ValueType()];
                                &raw const t_55
                            } as *const ValueType,
                            __size_: 1,
                        },
                    );
                    t_52.live()
                },
            );
        }
        // Test with br.
        // ------------------------------------
        //  func([i32]->[i32])
        //    kExprBlock, kWasmVoid,     //  1
        //      kExprBlock, kWasmVoid,   //  3
        //        kExprBr, 0,            //  5
        // ------------------------------------
        //        ...wasmI32Const(0),    //  7
        //        kExprReturn,           //  9
        // ------------------------------------
        //      kExprEnd,                // 10
        // ------------------------------------
        //      ...wasmI32Const(1),      // 11
        //      kExprReturn,             // 13
        // ------------------------------------
        //    kExprEnd,                  // 14
        // ------------------------------------
        //    ...wasmI32Const(-1),       // 15
        //  kExprEnd                     // 21
        // ------------------------------------
        {
            let mut t_58 = rt::room!([u8; 20]);
            rt::temp!(t_56, vector_JsType);
            let mut t_59 = rt::room!([WasmCodeRange; 6]);
            rt::temp!(t_57, vector_WasmCodeRange);
            rt::temp!(t_60, vector_ValueType);
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    vector_JsType::__Cr_ctor_T_25fe7(
                        t_56.p(),
                        initializer_list::<u8> {
                            __begin_: {
                                t_58 = [
                                    kExprBlock as u8,
                                    kVoidCode,
                                    kExprBlock as u8,
                                    kVoidCode,
                                    kExprBr as u8,
                                    0,
                                    kExprI32Const as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                    kExprReturn as u8,
                                    kExprEnd as u8,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprReturn as u8,
                                    kExprEnd as u8,
                                    kExprI32Const as u8,
                                    (255 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                                    (((-1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                                    (((-1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                                    (((-1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                                    ((-1i32 >> 28) & ((1 << 7) - 1)) as u8,
                                ];
                                &raw const t_58
                            } as *const u8,
                            __size_: 20,
                        },
                    );
                    t_56.live()
                },
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_57.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_59 = [
                                    WasmCodeRange::new_i32(0, 6),
                                    WasmCodeRange::new_i32(7, 9),
                                    WasmCodeRange::new_i32(10, 10),
                                    WasmCodeRange::new_i32(11, 13),
                                    WasmCodeRange::new_i32(14, 14),
                                    WasmCodeRange::new_i32(15, 21),
                                ];
                                &raw const t_59
                            } as *const WasmCodeRange,
                            __size_: 6,
                        },
                    );
                    t_57.live()
                },
                {
                    *t_60.p() = vector_ValueType::new();
                    t_60.live()
                },
            );
        }
        // Test with Ref branch.
        // -------------------------------------------
        //  func([i32]->[i32])
        //    kExprBlock, kWasmVoid,            //  1
        //      kExprRefNull, array_type_index, //  3
        //      kExprBrOnNull, 0,               //  5
        // -------------------------------------------
        //      ...wasmI32Const(1),             //  7
        //      kExprReturn,                    //  9
        // -------------------------------------------
        //    kExprEnd,                         // 10
        // -------------------------------------------
        //    ...wasmI32Const(0),               // 11
        //  kExprEnd                            // 13
        // -------------------------------------------
        // mutability
        // is_final
        let array_type_index = WasmModuleBuilder::AddArrayType(
            &raw mut (*this).base.builder_,
            Zone::internal_New_T_102_41a51::<ArrayType>(
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                ArrayType::new(
                    kWasmI32.to_ValueType(),
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                ),
            ),
            false,
            kNoSuperType,
        );
        {
            let mut t_63 = rt::room!([u8; 12]);
            rt::temp!(t_61, vector_JsType);
            let mut t_64 = rt::room!([WasmCodeRange; 4]);
            rt::temp!(t_62, vector_WasmCodeRange);
            rt::temp!(t_65, vector_ValueType);
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_v(),
                {
                    vector_JsType::__Cr_ctor_T_25fe7(
                        t_61.p(),
                        initializer_list::<u8> {
                            __begin_: {
                                t_63 = [
                                    kExprBlock as u8,
                                    kVoidCode,
                                    kExprRefNull as u8,
                                    ToByte_ModuleTypeIndex(array_type_index),
                                    kExprBrOnNull as u8,
                                    0,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprReturn as u8,
                                    kExprEnd as u8,
                                    kExprI32Const as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                ];
                                &raw const t_63
                            } as *const u8,
                            __size_: 12,
                        },
                    );
                    t_61.live()
                },
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_62.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_64 = [
                                    WasmCodeRange::new_i32(0, 6),
                                    WasmCodeRange::new_i32(7, 9),
                                    WasmCodeRange::new_i32(10, 10),
                                    WasmCodeRange::new_i32(11, 13),
                                ];
                                &raw const t_64
                            } as *const WasmCodeRange,
                            __size_: 4,
                        },
                    );
                    t_62.live()
                },
                {
                    *t_65.p() = vector_ValueType::new();
                    t_65.live()
                },
            );
        }
        // Test with nested legacy try/catch.
        // -----------------------------------------
        //  func([i32]->[i32])
        //    kExprTry, kWasmI32,             //  3
        //      ...wasmF32Const(3.14),        //  5
        //      ...wasmF32Const(3.14),        // 10
        //      kExprTry, kWasmI32,           // 15
        //        ...wasmI32Const(1),         // 17
        //        kExprThrow, except,         // 19
        // -----------------------------------------
        //      kExprCatch, except,           // 21
        // -----------------------------------------
        //        kExprTry, kWasmI32,         // 23
        //          ...wasmI32Const(2),       // 25
        //        kExprEnd,                   // 27
        // -----------------------------------------
        //      kExprCatchAll,                // 28
        // -----------------------------------------
        //        ...wasmI32Const(3),         // 29
        //      kExprEnd,                     // 31
        // -----------------------------------------
        //      kExprLocalSet, 0,             // 32
        //      kExprF32Ne,                   // 34
        //      kExprDrop,                    // 35
        //      kExprLocalGet, 0,             // 36
        //    kExprEnd,                       // 38
        //  kExprEnd                          // 39
        // -----------------------------------------

        let tag = WasmModuleBuilder::AddTag(&raw mut (*this).base.builder_, TestSignatures::v_v()) as u8;
        {
            let mut t_69 = rt::room!(f32);
            let mut t_70 = rt::room!(f32);
            let mut t_71 = rt::room!(f32);
            let mut t_72 = rt::room!(f32);
            let mut t_73 = rt::room!(f32);
            let mut t_74 = rt::room!(f32);
            let mut t_75 = rt::room!(f32);
            let mut t_76 = rt::room!(f32);
            let mut t_77 = rt::room!([u8; 36]);
            rt::temp!(t_66, vector_JsType);
            let mut t_78 = rt::room!([WasmCodeRange; 7]);
            rt::temp!(t_67, vector_WasmCodeRange);
            let mut t_79 = rt::room!([ValueType; 1]);
            rt::temp!(t_68, vector_ValueType);
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_v(),
                {
                    vector_JsType::__Cr_ctor_T_25fe7(
                        t_66.p(),
                        initializer_list::<u8> {
                            __begin_: {
                                t_69 = 3.14f64 as f32;
                                t_77 = [
                                    kExprTry as u8,
                                    kI32Code,
                                    kExprF32Const as u8,
                                    base_bit_cast_T_144_2b5b3::<f32, i32>(&raw const t_69) as u8,
                                    (base_bit_cast_T_144_2b5b3::<f32, u32>({
                                        t_70 = 3.14f64 as f32;
                                        &raw const t_70
                                    }) >> 8) as u8,
                                    (base_bit_cast_T_144_2b5b3::<f32, u32>({
                                        t_71 = 3.14f64 as f32;
                                        &raw const t_71
                                    }) >> 16) as u8,
                                    (base_bit_cast_T_144_2b5b3::<f32, u32>({
                                        t_72 = 3.14f64 as f32;
                                        &raw const t_72
                                    }) >> 24) as u8,
                                    kExprF32Const as u8,
                                    base_bit_cast_T_144_2b5b3::<f32, i32>({
                                        t_73 = 3.14f64 as f32;
                                        &raw const t_73
                                    }) as u8,
                                    (base_bit_cast_T_144_2b5b3::<f32, u32>({
                                        t_74 = 3.14f64 as f32;
                                        &raw const t_74
                                    }) >> 8) as u8,
                                    (base_bit_cast_T_144_2b5b3::<f32, u32>({
                                        t_75 = 3.14f64 as f32;
                                        &raw const t_75
                                    }) >> 16) as u8,
                                    (base_bit_cast_T_144_2b5b3::<f32, u32>({
                                        t_76 = 3.14f64 as f32;
                                        &raw const t_76
                                    }) >> 24) as u8,
                                    kExprTry as u8,
                                    kI32Code,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprThrow as u8,
                                    tag,
                                    kExprCatch as u8,
                                    tag,
                                    kExprTry as u8,
                                    kI32Code,
                                    kExprI32Const as u8,
                                    2 & (1u8 << 7).wrapping_sub(1),
                                    kExprEnd as u8,
                                    kExprCatchAll as u8,
                                    kExprI32Const as u8,
                                    3 & (1u8 << 7).wrapping_sub(1),
                                    kExprEnd as u8,
                                    kExprLocalSet as u8,
                                    0,
                                    kExprF32Ne as u8,
                                    kExprDrop as u8,
                                    kExprLocalGet as u8,
                                    0,
                                    kExprEnd as u8,
                                ];
                                &raw const t_77
                            } as *const u8,
                            __size_: 36,
                        },
                    );
                    t_66.live()
                },
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_67.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_78 = [
                                    WasmCodeRange::new_i32(0, 20),
                                    WasmCodeRange::new_i32(21, 22),
                                    WasmCodeRange::new_i32(23, 27),
                                    WasmCodeRange::new_i32(28, 28),
                                    WasmCodeRange::new_i32(29, 31),
                                    WasmCodeRange::new_i32(32, 38),
                                    WasmCodeRange::new_i32(39, 39),
                                ];
                                &raw const t_78
                            } as *const WasmCodeRange,
                            __size_: 7,
                        },
                    );
                    t_67.live()
                },
                {
                    vector_ValueType::__Cr_ctor_T_494ed(
                        t_68.p(),
                        initializer_list::<ValueType> {
                            __begin_: {
                                t_79 = [kWasmI32.to_ValueType()];
                                &raw const t_79
                            } as *const ValueType,
                            __size_: 1,
                        },
                    );
                    t_68.live()
                },
            );
        }
        // Test with nested legacy try/catch with no throw.
        // -----------------------------------------
        //  func([i32]->[i32])
        //    kExprTry, kWasmI32,             //  1
        //      ...wasmF32Const(3.14),        //  3
        //      ...wasmF32Const(3.14),        //  8
        //      kExprTry, kWasmI32,           // 13
        //        ...wasmI32Const(1),         // 15
        //      kExprCatch, except,           // 17
        // -----------------------------------------
        //        kExprTry, kWasmI32,         // 19
        //          ...wasmI32Const(2),       // 21
        //        kExprEnd,                   // 23
        // -----------------------------------------
        //      kExprCatchAll,                // 24
        // -----------------------------------------
        //        ...wasmI32Const(3),         // 25
        //      kExprEnd,                     // 27
        // -----------------------------------------
        //      kExprDrop,                    // 28
        //      kExprF32Ne,                   // 29
        //    kExprEnd,                       // 30
        // -----------------------------------------
        //  kExprEnd                          // 31
        // -----------------------------------------
        {
            let mut t_82 = rt::room!(f32);
            let mut t_83 = rt::room!(f32);
            let mut t_84 = rt::room!(f32);
            let mut t_85 = rt::room!(f32);
            let mut t_86 = rt::room!(f32);
            let mut t_87 = rt::room!(f32);
            let mut t_88 = rt::room!(f32);
            let mut t_89 = rt::room!(f32);
            let mut t_90 = rt::room!([u8; 30]);
            rt::temp!(t_80, vector_JsType);
            let mut t_91 = rt::room!([WasmCodeRange; 6]);
            rt::temp!(t_81, vector_WasmCodeRange);
            rt::temp!(t_92, vector_ValueType);
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_v(),
                {
                    vector_JsType::__Cr_ctor_T_25fe7(
                        t_80.p(),
                        initializer_list::<u8> {
                            __begin_: {
                                t_82 = 3.14f64 as f32;
                                t_90 = [
                                    kExprTry as u8,
                                    kI32Code,
                                    kExprF32Const as u8,
                                    base_bit_cast_T_144_2b5b3::<f32, i32>(&raw const t_82) as u8,
                                    (base_bit_cast_T_144_2b5b3::<f32, u32>({
                                        t_83 = 3.14f64 as f32;
                                        &raw const t_83
                                    }) >> 8) as u8,
                                    (base_bit_cast_T_144_2b5b3::<f32, u32>({
                                        t_84 = 3.14f64 as f32;
                                        &raw const t_84
                                    }) >> 16) as u8,
                                    (base_bit_cast_T_144_2b5b3::<f32, u32>({
                                        t_85 = 3.14f64 as f32;
                                        &raw const t_85
                                    }) >> 24) as u8,
                                    kExprF32Const as u8,
                                    base_bit_cast_T_144_2b5b3::<f32, i32>({
                                        t_86 = 3.14f64 as f32;
                                        &raw const t_86
                                    }) as u8,
                                    (base_bit_cast_T_144_2b5b3::<f32, u32>({
                                        t_87 = 3.14f64 as f32;
                                        &raw const t_87
                                    }) >> 8) as u8,
                                    (base_bit_cast_T_144_2b5b3::<f32, u32>({
                                        t_88 = 3.14f64 as f32;
                                        &raw const t_88
                                    }) >> 16) as u8,
                                    (base_bit_cast_T_144_2b5b3::<f32, u32>({
                                        t_89 = 3.14f64 as f32;
                                        &raw const t_89
                                    }) >> 24) as u8,
                                    kExprTry as u8,
                                    kI32Code,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprCatch as u8,
                                    tag,
                                    kExprTry as u8,
                                    kI32Code,
                                    kExprI32Const as u8,
                                    2 & (1u8 << 7).wrapping_sub(1),
                                    kExprEnd as u8,
                                    kExprCatchAll as u8,
                                    kExprI32Const as u8,
                                    3 & (1u8 << 7).wrapping_sub(1),
                                    kExprEnd as u8,
                                    kExprDrop as u8,
                                    kExprF32Ne as u8,
                                    kExprEnd as u8,
                                ];
                                &raw const t_90
                            } as *const u8,
                            __size_: 30,
                        },
                    );
                    t_80.live()
                },
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_81.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_91 = [
                                    WasmCodeRange::new_i32(0, 18),
                                    WasmCodeRange::new_i32(19, 23),
                                    WasmCodeRange::new_i32(24, 24),
                                    WasmCodeRange::new_i32(25, 27),
                                    WasmCodeRange::new_i32(28, 30),
                                    WasmCodeRange::new_i32(31, 31),
                                ];
                                &raw const t_91
                            } as *const WasmCodeRange,
                            __size_: 6,
                        },
                    );
                    t_81.live()
                },
                {
                    *t_92.p() = vector_ValueType::new();
                    t_92.live()
                },
            );
        }
        // Test with new exception handling with no throw.
        // -----------------------------------------
        //  func([i32]->[i32])
        //      kExprBlock, kWasmVoid,        //  1
        //        kExprTryTable, kWasmI32, 1, //  3
        //        kCatchNoRef, except, 0,
        //          kExprLocalGet, 0,         //  9
        //          kExprI32Eqz,              // 11
        //          kExprIf, kWasmVoid,       // 12
        // -----------------------------------------
        //            kExprI32Const, 23,      // 14
        //            kExprBr, 1,             // 16
        // -----------------------------------------
        //          kExprEnd,                 // 18
        // -----------------------------------------
        //          kExprI32Const, 42,        // 19
        //        kExprEnd,                   // 21
        // -----------------------------------------
        //        kExprReturn,                // 22
        // -----------------------------------------
        //      kExprEnd,                     // 23
        // -----------------------------------------
        //      kExprI32Const, 23             // 24
        //  kExprEnd                          // 26
        // -----------------------------------------
        {
            let mut t_95 = rt::room!([u8; 25]);
            rt::temp!(t_93, vector_JsType);
            let mut t_96 = rt::room!([WasmCodeRange; 7]);
            rt::temp!(t_94, vector_WasmCodeRange);
            rt::temp!(t_97, vector_ValueType);
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    vector_JsType::__Cr_ctor_T_25fe7(
                        t_93.p(),
                        initializer_list::<u8> {
                            __begin_: {
                                t_95 = [
                                    kExprBlock as u8,
                                    kVoidCode,
                                    kExprTryTable as u8,
                                    kI32Code,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kCatch,
                                    tag,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                    kExprLocalGet as u8,
                                    0,
                                    kExprI32Eqz as u8,
                                    kExprIf as u8,
                                    kVoidCode,
                                    kExprI32Const as u8,
                                    23 & (1u8 << 7).wrapping_sub(1),
                                    kExprBr as u8,
                                    1,
                                    kExprEnd as u8,
                                    kExprI32Const as u8,
                                    42 & (1u8 << 7).wrapping_sub(1),
                                    kExprEnd as u8,
                                    kExprReturn as u8,
                                    kExprEnd as u8,
                                    kExprI32Const as u8,
                                    23 & (1u8 << 7).wrapping_sub(1),
                                ];
                                &raw const t_95
                            } as *const u8,
                            __size_: 25,
                        },
                    );
                    t_93.live()
                },
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_94.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_96 = [
                                    WasmCodeRange::new_i32(0, 13),
                                    WasmCodeRange::new_i32(14, 17),
                                    WasmCodeRange::new_i32(18, 18),
                                    WasmCodeRange::new_i32(19, 21),
                                    WasmCodeRange::new_i32(22, 22),
                                    WasmCodeRange::new_i32(23, 23),
                                    WasmCodeRange::new_i32(24, 26),
                                ];
                                &raw const t_96
                            } as *const WasmCodeRange,
                            __size_: 7,
                        },
                    );
                    t_94.live()
                },
                {
                    *t_97.p() = vector_ValueType::new();
                    t_97.live()
                },
            );
        }
        // Test with new exception handling.
        // ------------------------------------------------------------
        //  func([i32]->[i32])
        //    kExprBlock, kWasmVoid,                            //  1
        //      kExprTryTable, kWasmI32, 1, kCatch, except, 0,  //  3
        //        kExprLocalGet, 0,                             //  9
        //        kExprI32Eqz,                                  // 11
        //        kExprIf, kWasmVoid,                           // 12
        // -----------------------------------------------------------
        //          kExprThrow, except,                         // 14
        // -----------------------------------------------------------
        //        kExprEnd,                                     // 16
        // -----------------------------------------------------------
        //        kExprI32Const, 42,                            // 17
        //      kExprEnd,                                       // 19
        // ------------------------------------------------------------
        //      kExprBr, 1,                                     // 20
        // -----------------------------------------------------------
        //    kExprEnd,                                         // 22
        // -----------------------------------------------------------
        //    kExprI32Const, 23                                 // 23
        //  kExprEnd                                            // 25
        // -----------------------------------------------------------
        {
            let mut t_100 = rt::room!([u8; 24]);
            rt::temp!(t_98, vector_JsType);
            let mut t_101 = rt::room!([WasmCodeRange; 7]);
            rt::temp!(t_99, vector_WasmCodeRange);
            rt::temp!(t_102, vector_ValueType);
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    vector_JsType::__Cr_ctor_T_25fe7(
                        t_98.p(),
                        initializer_list::<u8> {
                            __begin_: {
                                t_100 = [
                                    kExprBlock as u8,
                                    kVoidCode,
                                    kExprTryTable as u8,
                                    kI32Code,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kCatch,
                                    tag,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                    kExprLocalGet as u8,
                                    0,
                                    kExprI32Eqz as u8,
                                    kExprIf as u8,
                                    kVoidCode,
                                    kExprThrow as u8,
                                    tag,
                                    kExprEnd as u8,
                                    kExprI32Const as u8,
                                    42 & (1u8 << 7).wrapping_sub(1),
                                    kExprEnd as u8,
                                    kExprBr as u8,
                                    1,
                                    kExprEnd as u8,
                                    kExprI32Const as u8,
                                    23 & (1u8 << 7).wrapping_sub(1),
                                ];
                                &raw const t_100
                            } as *const u8,
                            __size_: 24,
                        },
                    );
                    t_98.live()
                },
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_99.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_101 = [
                                    WasmCodeRange::new_i32(0, 13),
                                    WasmCodeRange::new_i32(14, 15),
                                    WasmCodeRange::new_i32(16, 16),
                                    WasmCodeRange::new_i32(17, 19),
                                    WasmCodeRange::new_i32(20, 21),
                                    WasmCodeRange::new_i32(22, 22),
                                    WasmCodeRange::new_i32(23, 25),
                                ];
                                &raw const t_101
                            } as *const WasmCodeRange,
                            __size_: 7,
                        },
                    );
                    t_99.live()
                },
                {
                    *t_102.p() = vector_ValueType::new();
                    t_102.live()
                },
            );
        }
        // Test with complex code.
        // ------------------------------------------
        //  func([i32]->[i32])
        //    kExprLocalGet, 0,               //  3
        //    kExprIf, kWasmVoid,             //  5
        // -----------------------------------------
        //      kExprI32Const, 5,             //  7
        //      kExprLocalSet, 1,             //  9
        //      kExprLocalGet, 0,             // 11
        //      kExprIf, kWasmVoid,           // 13
        // -----------------------------------------
        //        kExprLoop, kWasmVoid,       // 15
        //          kExprBlock, 0,            // 17
        //            kExprLocalGet, 0,       // 19
        //            kExprIf, kWasmVoid,     // 21
        // -----------------------------------------
        //              ...wasmI32Const(1),   // 23
        //              kExprDrop,            // 25
        //              kExprBr, 1,           // 26
        // -----------------------------------------
        //            kExprEnd,               // 28
        // -----------------------------------------
        //            kExprLocalGet, 1,       // 29
        //            kExprBrIf, 0,           // 31
        // -----------------------------------------
        //            ...wasmI32Const(1),     // 33
        //            kExprDrop,              // 35
        //          kExprEnd,                 // 36
        // -----------------------------------------
        //          kExprLocalGet, 1,         // 37
        //          ...wasmI32Const(1),       // 39
        //          kExprI32Sub,              // 41
        //          kExprLocalTee, 1,         // 42
        //          ...wasmI32Const(0),       // 44
        //          kExprI32Ne,               // 46
        //          kExprBrIf, 0,             // 47
        // -----------------------------------------
        //          ...wasmI32Const(1),       // 49
        //          kExprDrop,                // 51
        //        kExprEnd,                   // 52
        // -----------------------------------------
        //        ...wasmI32Const(1),         // 53
        //        kExprDrop,                  // 55
        //      kExprEnd,                     // 56
        // -----------------------------------------
        //      ...wasmI32Const(1),           // 57
        //      kExprDrop,                    // 59
        //    kExprElse,                      // 60
        // -----------------------------------------
        //      ...wasmI32Const(1),           // 61
        //      ...wasmI32Const(2),           // 63
        //      kExprI32Add,                  // 65
        //      kExprDrop,                    // 66
        //    kExprEnd,                       // 67
        //  kExprEnd                          // 68
        // -----------------------------------------
        {
            let mut t_106 = rt::room!([u8; 65]);
            rt::temp!(t_103, vector_JsType);
            let mut t_107 = rt::room!([WasmCodeRange; 13]);
            rt::temp!(t_104, vector_WasmCodeRange);
            let mut t_108 = rt::room!([ValueType; 1]);
            rt::temp!(t_105, vector_ValueType);
            WasmBasicBlockCalculatorTest::TestFunction(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::v_i(),
                {
                    vector_JsType::__Cr_ctor_T_25fe7(
                        t_103.p(),
                        initializer_list::<u8> {
                            __begin_: {
                                t_106 = [
                                    kExprLocalGet as u8,
                                    0,
                                    kExprIf as u8,
                                    kVoidCode,
                                    kExprI32Const as u8,
                                    5 & (1u8 << 7).wrapping_sub(1),
                                    kExprLocalSet as u8,
                                    1,
                                    kExprLocalGet as u8,
                                    0,
                                    kExprIf as u8,
                                    kVoidCode,
                                    kExprLoop as u8,
                                    kVoidCode,
                                    kExprBlock as u8,
                                    kVoidCode,
                                    kExprLocalGet as u8,
                                    0,
                                    kExprIf as u8,
                                    kVoidCode,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprDrop as u8,
                                    kExprBr as u8,
                                    1,
                                    kExprEnd as u8,
                                    kExprLocalGet as u8,
                                    1,
                                    kExprBrIf as u8,
                                    0,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprDrop as u8,
                                    kExprEnd as u8,
                                    kExprLocalGet as u8,
                                    1,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprI32Sub as u8,
                                    kExprLocalTee as u8,
                                    1,
                                    kExprI32Const as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                    kExprI32Ne as u8,
                                    kExprBrIf as u8,
                                    0,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprDrop as u8,
                                    kExprEnd as u8,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprDrop as u8,
                                    kExprEnd as u8,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprDrop as u8,
                                    kExprElse as u8,
                                    kExprI32Const as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    kExprI32Const as u8,
                                    2 & (1u8 << 7).wrapping_sub(1),
                                    kExprI32Add as u8,
                                    kExprDrop as u8,
                                    kExprEnd as u8,
                                ];
                                &raw const t_106
                            } as *const u8,
                            __size_: 65,
                        },
                    );
                    t_103.live()
                },
                {
                    vector_WasmCodeRange::__Cr_ctor_T_494ed(
                        t_104.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin_: {
                                t_107 = [
                                    WasmCodeRange::new_i32(0, 6),
                                    WasmCodeRange::new_i32(7, 14),
                                    WasmCodeRange::new_i32(15, 22),
                                    WasmCodeRange::new_i32(23, 27),
                                    WasmCodeRange::new_i32(28, 28),
                                    WasmCodeRange::new_i32(29, 32),
                                    WasmCodeRange::new_i32(33, 36),
                                    WasmCodeRange::new_i32(37, 48),
                                    WasmCodeRange::new_i32(49, 52),
                                    WasmCodeRange::new_i32(53, 56),
                                    WasmCodeRange::new_i32(57, 60),
                                    WasmCodeRange::new_i32(61, 67),
                                    WasmCodeRange::new_i32(68, 68),
                                ];
                                &raw const t_107
                            } as *const WasmCodeRange,
                            __size_: 13,
                        },
                    );
                    t_104.live()
                },
                {
                    vector_ValueType::__Cr_ctor_T_494ed(
                        t_105.p(),
                        initializer_list::<ValueType> {
                            __begin_: {
                                t_108 = [kWasmI32.to_ValueType()];
                                &raw const t_108
                            } as *const ValueType,
                            __size_: 1,
                        },
                    );
                    t_105.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmBasicBlockCalculatorTest::ctor(this as *mut WasmBasicBlockCalculatorTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test_test_info_() {
    *WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ac1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmBasicBlockCalculatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestBasicBlockCalculator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/basic-block-calculator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    116,
                );
                t_2.live()
            },
            GetTypeId_WasmBasicBlockCalculatorTest(),
            SuiteApiResolver::<WasmBasicBlockCalculatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/basic-block-calculator-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver::<WasmBasicBlockCalculatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/basic-block-calculator-unittest.cc".as_ptr(),
                116,
            ),
            unique_ptr_9ac1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test>,
                >(TestFactoryImpl::<
                    WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test,
                >::internal_new_2e495());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmBasicBlockCalculatorTest::dtor(this as *mut WasmBasicBlockCalculatorTest);
    }
}

/// Test with br_table.
/// ---------------------------------------------------
///  func([i32]->[i32])
///    kExprBlock, kWasmVoid,                    //  1
///      kExprBlock, kWasmVoid,                  //  3
///        kExprBlock, kWasmVoid,                //  5
///          kExprBlock, kWasmVoid,              //  7
///            kExprBlock, kWasmVoid,            //  9
///              kExprLocalGet, 0,               // 11
///              kExprBrTable, 4, 0, 1, 2, 3, 4, // 13
/// ---------------------------------------------------
///            kExprEnd,                         // 20
/// ---------------------------------------------------
///            kExprLocalGet, 1,                 // 21
///            kExprLocalGet, 2,                 // 23
///            kExprF64Add,                      // 25
///            kExprReturn,                      // 26
/// ---------------------------------------------------
///          kExprEnd,                           // 27
/// ---------------------------------------------------
///          kExprLocalGet, 1,                   // 28
///          kExprLocalGet, 2,                   // 30
///          kExprF64Sub,                        // 32
///          kExprReturn,                        // 33
/// ---------------------------------------------------
///       kExprEnd,                              // 34
/// ---------------------------------------------------
///        kExprLocalGet, 1,                     // 35
///        kExprLocalGet, 2,                     // 37
///        kExprF64Mul,                          // 39
///        kExprReturn,                          // 40
/// ---------------------------------------------------
///      kExprEnd,                               // 41
/// ---------------------------------------------------
///      kExprLocalGet, 1,                       // 42
///      kExprLocalGet, 2,                       // 44
///      kExprF64Div,                            // 46
///      kExprReturn,                            // 47
/// ---------------------------------------------------
///    kExprEnd,                                 // 48
/// ---------------------------------------------------
///    ...wasmF64Const(.0),                      // 49
///  kExprEnd                                    // 58
/// ---------------------------------------------------
pub static WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test_TestBody_d_idd_sig: rt::Global<
    FixedSizeSignature_ValueType_1_3,
> = rt::Global::zeroed();

pub static WasmBasicBlockCalculatorTest_TestBasicBlockCalculator_Test_TestBody_d_idd_sig_guard: rt::StaticGuard =
    rt::StaticGuard::new();
