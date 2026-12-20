// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/basic-block-calculator-unittest.cc

use crate::include::v8_metrics::RecorderContextId;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrWasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest, allocator, eq_x, make_unique, shared_ptr,
};
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorValueTypeAllocator, VectorWasmCodeRange, VectorWasmFunction, VectorWasmType};
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of, unique_copy_of_2};
use crate::src::base::vector::ConstVector;
use crate::src::codegen::signature::{
    FixedSizeSignature0, FixedSizeSignature0ValueType1, FixedSizeSignature3ValueType, Signature,
};
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::wasm::basic_block_calculator::BasicBlockCalculator;
use crate::src::wasm::compilation_environment::{CompilationEnv, WireBytesStorage};
use crate::src::wasm::module_compiler::compile_to_native_module;
use crate::src::wasm::module_decoder::decode_wasm_module;
use crate::src::wasm::pgo::ProfileInformation;
use crate::src::wasm::struct_types::ArrayType;
use crate::src::wasm::value_type::{NO_SUPER_TYPE, ValueType, WASM_F64, WASM_I32};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{CATCH, I32_CODE, VOID_CODE};
use crate::src::wasm::wasm_features::{CompileTimeImports, WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmModule, WireBytesRef};
use crate::src::wasm::wasm_module_builder::{WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_opcodes::{
    EXPR_BLOCK, EXPR_BR, EXPR_BR_IF, EXPR_BR_ON_NULL, EXPR_BR_TABLE, EXPR_CATCH, EXPR_CATCH_ALL, EXPR_DROP, EXPR_ELSE,
    EXPR_END, EXPR_F32_CONST, EXPR_F32_NE, EXPR_F64_ADD, EXPR_F64_CONST, EXPR_F64_DIV, EXPR_F64_MUL, EXPR_F64_SUB,
    EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I32_EQ, EXPR_I32_EQZ, EXPR_I32_MUL, EXPR_I32_NE, EXPR_I32_SUB, EXPR_IF,
    EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOCAL_TEE, EXPR_LOOP, EXPR_REF_NULL, EXPR_RETURN, EXPR_THROW, EXPR_TRY,
    EXPR_TRY_TABLE, EXPR_UNREACHABLE,
};
use crate::src::wasm::wasm_result::{ErrorThrower, Result};
use crate::src::zone::zone::Zone;
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::{to_byte_module_type_index, u32v_1, u32v_1_3};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_basic_block_calculator_test;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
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
pub struct TestWireBytesStorage {
    pub base: WireBytesStorage,
    pub wire_bytes: UniqueArray<u8, *const u8>,
}

impl TestWireBytesStorage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniqueArray::<u8, *const u8>::destroy(&raw mut (*this).wire_bytes);
        WireBytesStorage::destroy(this as *mut WireBytesStorage);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, wire_bytes: *mut UniqueArray<u8, *const u8>) {
        *(this as *mut WireBytesStorage) = WireBytesStorage::new();
        (*this).base.vptr = &raw const TEST_WIRE_BYTES_STORAGE_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t, UniqueArray<u8>);
            unique_copy_of::<u8, *const UniqueArray<u8, *const u8>, UniqueArray<u8, *const u8>>(t.p(), wire_bytes);
            UniqueArray::<u8, *const u8>::construct_2(&raw mut (*this).wire_bytes, t.live());
        }
    }

    #[inline]
    pub unsafe fn get_code(this: *const Self, ref_: WireBytesRef) -> ConstVector<u8> {
        ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::subspan_u8(
            &raw const (*this).wire_bytes,
            ref_.offset() as usize,
            ref_.length() as usize,
        ))
    }

    #[inline]
    pub unsafe fn get_module_bytes(this: *const Self) -> optional<ModuleWireBytes> {
        optional::<ModuleWireBytes>::with_v(UniqueArray::<u8, *const u8>::as_span(&raw const (*this).wire_bytes))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWireBytesStorageVtable {
    pub destroy: unsafe fn(*mut TestWireBytesStorage),
    pub delete: unsafe fn(*mut TestWireBytesStorage),
    pub get_code: unsafe fn(*const TestWireBytesStorage, usize) -> ConstVector<u8>,
    pub get_module_bytes: unsafe fn(*const TestWireBytesStorage) -> optional<ModuleWireBytes>,
}

impl rt::Destroy for TestWireBytesStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestWireBytesStorage) { TestWireBytesStorage::destroy(this) }
}

pub static TEST_WIRE_BYTES_STORAGE_VTABLE: rt::Const<(rt::VTable<TestWireBytesStorageVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWireBytesStorageVtable {
            destroy: TestWireBytesStorage::destroy,
            delete: |p0| unsafe {
                TestWireBytesStorage::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_code: |p0, p1| unsafe { TestWireBytesStorage::get_code(p0, rt::same_bytes(p1)) },
            get_module_bytes: TestWireBytesStorage::get_module_bytes,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBasicBlockCalculatorTest {
    pub base: WithZoneMixinTestWithIsolate,
    pub builder: WasmModuleBuilder,
}

impl WasmBasicBlockCalculatorTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WASM_BASIC_BLOCK_CALCULATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        WasmModuleBuilder::destroy(&raw mut (*this).builder);
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BASIC_BLOCK_CALCULATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        WasmModuleBuilder::construct(
            &raw mut (*this).builder,
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
        );
    }

    #[inline]
    pub unsafe fn compile_native_module(
        this: *mut Self,
        module_bytes: *mut UniqueArray<u8, *const u8>,
        detected_features: *mut WasmDetectedFeatures,
    ) -> shared_ptr<NativeModule> {
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module(
                WasmEnabledFeatures::all(),
                ConstVector::<u8>::from_span(UniqueArray::<u8, *const u8>::as_span(module_bytes)),
                false,
                detected_features
            )
        );
        check!(Result::<shared_ptr<WasmModule>>::ok(result), c"result.ok()");
        rt::object!(
            thrower = ErrorThrower::construct(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                rt::EMPTY.as_ptr()
            )
        );
        let no_compilation_id: i32 = 0;
        let no_profile_information: *mut ProfileInformation = std::ptr::null_mut::<ProfileInformation>();
        let mut native_module: shared_ptr<NativeModule> = {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8, *const u8>);
            compile_to_native_module(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                WasmEnabledFeatures::all(),
                *detected_features,
                {
                    CompileTimeImports::construct(t.p());
                    t.live()
                },
                thrower,
                shared_ptr::<WasmModule, *const WasmModule>::from_shared_ptr_move(
                    Result::<shared_ptr<WasmModule>>::value_mut(result),
                ),
                {
                    UniqueArray::<u8, *const u8>::construct(t_2.p(), module_bytes);
                    t_2.live()
                },
                no_compilation_id,
                RecorderContextId::empty(),
                no_profile_information,
            )
        };
        let _native_module = rt::guard(&raw mut native_module);
        check!(!ErrorThrower::error(thrower), c"!thrower.error()");
        rt::check!(
            !eq_x::<NativeModule>(native_module, std::ptr::null_mut::<rt::c_void>()),
            v8_fatal,
            c"(native_module) != nullptr"
        );
        core::mem::forget(_native_module);
        native_module
    }

    #[inline]
    pub unsafe fn do_coverage_results_match_expectations(
        this: *mut Self,
        result: ConstVector<WasmCodeRange>,
        expectation: *const VectorWasmCodeRange,
    ) -> bool {
        if result.size() != VectorWasmCodeRange::size(expectation) {
            return false;
        }
        for i in 0..result.size() {
            if (*result.index(i)).start != (*VectorWasmCodeRange::index_const(expectation, i)).start
                || (*result.index(i)).end != (*VectorWasmCodeRange::index_const(expectation, i)).end
            {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn test_function(
        this: *mut Self,
        sig: *const Signature<ValueType>,
        code_bytes: *const VectorWasmType,
        expectations: *const VectorWasmCodeRange,
        locals: *mut VectorValueTypeAllocator,
    ) {
        let func_index = WasmModuleBuilder::num_declared_functions(&raw mut (*this).builder);
        let func_builder = WasmModuleBuilder::add_function(&raw mut (*this).builder, sig);
        for local_type in rt::values(
            VectorValueTypeAllocator::begin_const(locals).__i,
            VectorValueTypeAllocator::end_const(locals).__i,
        ) {
            WasmFunctionBuilder::add_local(func_builder, local_type);
        }
        WasmFunctionBuilder::emit_code_str(
            func_builder,
            VectorWasmType::data_const(code_bytes),
            VectorWasmType::size(code_bytes) as u32,
        );
        WasmFunctionBuilder::emit(func_builder, EXPR_END);
        let mut buffer = ZoneBuffer::new(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            ZoneBuffer::INITIAL_SIZE,
        );
        WasmModuleBuilder::write_to(&raw const (*this).builder, &raw mut buffer);
        rt::local!(bytes, UniqueArray<u8, *const u8>);
        {
            rt::temp!(t, UniqueArray<u8>);
            unique_copy_of_2::<u8, *const ZoneBuffer, ZoneBuffer>(t.p(), &raw const buffer);
            UniqueArray::<u8, *const u8>::construct_2(bytes, t.live());
        }
        let _bytes = rt::guard(bytes);
        rt::object!(wire_bytes_storage = TestWireBytesStorage::construct(bytes));
        let mut detected_features = WasmDetectedFeatures::new();
        rt::scoped!(
            shared_ptr<NativeModule>,
            native_module = Self::compile_native_module(this, bytes, &raw mut detected_features)
        );
        rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module.get()));
        let func = VectorWasmFunction::index_const(&raw const (*env.module).functions, func_index as usize);
        let code = TestWireBytesStorage::get_code(wire_bytes_storage, (*func).code);
        let mut basic_block_calculator = BasicBlockCalculator::new(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            code,
        );
        BasicBlockCalculator::compute_basic_blocks(&raw mut basic_block_calculator);
        let code_ranges = BasicBlockCalculator::get_code_ranges(&raw const basic_block_calculator);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Self::do_coverage_results_match_expectations(
                        this,
                        code_ranges,
                        expectations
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
                            __data: c"../../test/unittests/wasm/basic-block-calculator-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        110,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DoCoverageResultsMatchExpectations(code_ranges, expectations)".as_ptr(),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBasicBlockCalculatorTestVtable {
    pub destroy: unsafe fn(*mut WasmBasicBlockCalculatorTest),
    pub delete: unsafe fn(*mut WasmBasicBlockCalculatorTest),
    pub set_up: unsafe fn(*mut WasmBasicBlockCalculatorTest),
    pub tear_down: unsafe fn(*mut WasmBasicBlockCalculatorTest),
    pub test_body: unsafe fn(*mut WasmBasicBlockCalculatorTest),
    pub setup: unsafe fn(*mut WasmBasicBlockCalculatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BASIC_BLOCK_CALCULATOR_TEST_VTABLE: rt::Const<(rt::VTable<WasmBasicBlockCalculatorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmBasicBlockCalculatorTestVtable {
            destroy: WasmBasicBlockCalculatorTest::destroy,
            delete: |p0| unsafe {
                WasmBasicBlockCalculatorTest::destroy(p0);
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
pub struct WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest {
    pub base: WasmBasicBlockCalculatorTest,
}

impl WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_allow_mixed_eh_for_testing, true);
        let sigs = rt::room!(TestSignatures);
        // Test with simple Wasm code.
        // -----------------------------
        //  func([]->[i32])
        //    ...wasmI32Const(42), // 1
        //    ...wasmI32Const(11), // 3
        //    EXPR_I32_ADD,         // 5
        //  EXPR_END               // 6
        // -----------------------------
        {
            let mut t = rt::room!([u8; 5]);
            rt::temp!(t_3, VectorWasmType);
            let mut t_4 = rt::room!([WasmCodeRange; 1]);
            rt::temp!(t_2, VectorWasmCodeRange);
            rt::temp!(t_5, VectorValueTypeAllocator);
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_v(),
                {
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(
                        t_3.p(),
                        initializer_list::<u8> {
                            __begin: {
                                t = [
                                    EXPR_I32_CONST as u8,
                                    42 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_I32_CONST as u8,
                                    11 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_I32_ADD as u8,
                                ];
                                &raw const t
                            } as *const u8,
                            __size: 5,
                        },
                    );
                    t_3.live()
                },
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_4 = [WasmCodeRange::with_start(0, 6)];
                                &raw const t_4
                            } as *const WasmCodeRange,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    *t_5.p() = VectorValueTypeAllocator::new();
                    t_5.live()
                },
            );
        }
        // Test with unreachable code.
        // -----------------------------
        //  func([]->[i32])
        //    EXPR_UNREACHABLE,    // 1
        // -----------------------------
        //    ...wasmI32Const(42), // 2
        //    ...wasmI32Const(11), // 4
        //    EXPR_I32_ADD,         // 6
        //  EXPR_END               // 7
        // -----------------------------
        {
            let mut t = rt::room!([u8; 6]);
            rt::temp!(t_2, VectorWasmType);
            let mut t_3 = rt::room!([WasmCodeRange; 2]);
            rt::temp!(t_4, VectorWasmCodeRange);
            rt::temp!(t_5, VectorValueTypeAllocator);
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_v(),
                {
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(
                        t_2.p(),
                        initializer_list::<u8> {
                            __begin: {
                                t = [
                                    EXPR_UNREACHABLE as u8,
                                    EXPR_I32_CONST as u8,
                                    42 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_I32_CONST as u8,
                                    11 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_I32_ADD as u8,
                                ];
                                &raw const t
                            } as *const u8,
                            __size: 6,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_3 = [WasmCodeRange::with_start(0, 1), WasmCodeRange::with_start(2, 7)];
                                &raw const t_3
                            } as *const WasmCodeRange,
                            __size: 2,
                        },
                    );
                    t_4.live()
                },
                {
                    *t_5.p() = VectorValueTypeAllocator::new();
                    t_5.live()
                },
            );
        }
        // Test with br_if and return.
        // -----------------------------------
        //  func([i32]->[i32])
        //    EXPR_BLOCK, WASM_VOID,    //  1
        //      EXPR_LOCAL_GET, 0,       //  3
        //      EXPR_BR_IF, 0,           //  5
        // -----------------------------------
        //      ...wasmI32Const(1),     //  7
        //      EXPR_RETURN,            //  9
        // -----------------------------------
        //    EXPR_END,                 // 10
        // -----------------------------------
        //    ...wasmI32Const(0),       // 11
        //  EXPR_END                    // 13
        // -----------------------------------
        {
            let mut t = rt::room!([u8; 12]);
            rt::temp!(t_2, VectorWasmType);
            let mut t_3 = rt::room!([WasmCodeRange; 4]);
            rt::temp!(t_4, VectorWasmCodeRange);
            rt::temp!(t_5, VectorValueTypeAllocator);
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(
                        t_2.p(),
                        initializer_list::<u8> {
                            __begin: {
                                t = [
                                    EXPR_BLOCK as u8,
                                    VOID_CODE,
                                    EXPR_LOCAL_GET as u8,
                                    0,
                                    EXPR_BR_IF as u8,
                                    0,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_RETURN as u8,
                                    EXPR_END as u8,
                                    EXPR_I32_CONST as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                ];
                                &raw const t
                            } as *const u8,
                            __size: 12,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_3 = [
                                    WasmCodeRange::with_start(0, 6),
                                    WasmCodeRange::with_start(7, 9),
                                    WasmCodeRange::with_start(10, 10),
                                    WasmCodeRange::with_start(11, 13),
                                ];
                                &raw const t_3
                            } as *const WasmCodeRange,
                            __size: 4,
                        },
                    );
                    t_4.live()
                },
                {
                    *t_5.p() = VectorValueTypeAllocator::new();
                    t_5.live()
                },
            );
        }
        // Test with if/end.
        // -----------------------------------
        //  func([i32]->[i32])
        //    EXPR_LOCAL_GET, 0,         //  1
        //    EXPR_IF, WASM_VOID,       //  3
        // -----------------------------------
        //      ...wasmI32Const(0),     //  5
        //      EXPR_RETURN,            //  7
        // -----------------------------------
        //    EXPR_END,                 //  8
        // -----------------------------------
        //    ...wasmI32Const(1),       //  9
        //  EXPR_END                    // 11
        // -----------------------------------
        {
            let mut t = rt::room!([u8; 10]);
            rt::temp!(t_2, VectorWasmType);
            let mut t_3 = rt::room!([WasmCodeRange; 4]);
            rt::temp!(t_4, VectorWasmCodeRange);
            rt::temp!(t_5, VectorValueTypeAllocator);
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(
                        t_2.p(),
                        initializer_list::<u8> {
                            __begin: {
                                t = [
                                    EXPR_LOCAL_GET as u8,
                                    0,
                                    EXPR_IF as u8,
                                    VOID_CODE,
                                    EXPR_I32_CONST as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_RETURN as u8,
                                    EXPR_END as u8,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                ];
                                &raw const t
                            } as *const u8,
                            __size: 10,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_3 = [
                                    WasmCodeRange::with_start(0, 4),
                                    WasmCodeRange::with_start(5, 7),
                                    WasmCodeRange::with_start(8, 8),
                                    WasmCodeRange::with_start(9, 11),
                                ];
                                &raw const t_3
                            } as *const WasmCodeRange,
                            __size: 4,
                        },
                    );
                    t_4.live()
                },
                {
                    *t_5.p() = VectorValueTypeAllocator::new();
                    t_5.live()
                },
            );
        }
        // Test with if/else/end.
        // -----------------------------------
        //  func([i32]->[i32])
        //    EXPR_LOCAL_GET, 0,         //  1
        //    EXPR_IF, WASM_VOID,       //  3
        // -----------------------------------
        //      ...wasmI32Const(0),     //  5
        //      EXPR_RETURN,            //  7
        // -----------------------------------
        //    EXPR_ELSE,                //  8
        // -----------------------------------
        //    ...wasmI32Const(1),       //  9
        //      EXPR_RETURN,            // 11
        // -----------------------------------
        //    EXPR_END,                 // 12
        // -----------------------------------
        //    ...wasmI32Const(-1),      // 13
        //  EXPR_END                    // 19
        // -----------------------------------
        {
            let mut t = rt::room!([u8; 18]);
            rt::temp!(t_2, VectorWasmType);
            let mut t_3 = rt::room!([WasmCodeRange; 6]);
            rt::temp!(t_4, VectorWasmCodeRange);
            rt::temp!(t_5, VectorValueTypeAllocator);
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(
                        t_2.p(),
                        initializer_list::<u8> {
                            __begin: {
                                t = [
                                    EXPR_LOCAL_GET as u8,
                                    0,
                                    EXPR_IF as u8,
                                    VOID_CODE,
                                    EXPR_I32_CONST as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_RETURN as u8,
                                    EXPR_ELSE as u8,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_RETURN as u8,
                                    EXPR_END as u8,
                                    EXPR_I32_CONST as u8,
                                    (255 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                                    (((-1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                                    (((-1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                                    (((-1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                                    ((-1i32 >> 28) & ((1 << 7) - 1)) as u8,
                                ];
                                &raw const t
                            } as *const u8,
                            __size: 18,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_3 = [
                                    WasmCodeRange::with_start(0, 4),
                                    WasmCodeRange::with_start(5, 7),
                                    WasmCodeRange::with_start(8, 8),
                                    WasmCodeRange::with_start(9, 11),
                                    WasmCodeRange::with_start(12, 12),
                                    WasmCodeRange::with_start(13, 19),
                                ];
                                &raw const t_3
                            } as *const WasmCodeRange,
                            __size: 6,
                        },
                    );
                    t_4.live()
                },
                {
                    *t_5.p() = VectorValueTypeAllocator::new();
                    t_5.live()
                },
            );
        }
        // Test with if/else/end with branch.
        // -----------------------------------
        //  func([i32]->[i32])
        //    EXPR_LOCAL_GET, 0,         //  1
        //    EXPR_IF, WASM_VOID,       //  3
        // -----------------------------------
        //      EXPR_BR, 0,             //  5
        // -----------------------------------
        //    EXPR_ELSE,                //  7
        // -----------------------------------
        //    ...wasmI32Const(1),       //  8
        //      EXPR_RETURN,            // 10
        // -----------------------------------
        //    EXPR_END,                 // 11
        // -----------------------------------
        //    ...wasmI32Const(0),       // 12
        //  EXPR_END                    // 14
        // -----------------------------------
        {
            let mut t = rt::room!([u8; 13]);
            rt::temp!(t_2, VectorWasmType);
            let mut t_3 = rt::room!([WasmCodeRange; 6]);
            rt::temp!(t_4, VectorWasmCodeRange);
            rt::temp!(t_5, VectorValueTypeAllocator);
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(
                        t_2.p(),
                        initializer_list::<u8> {
                            __begin: {
                                t = [
                                    EXPR_LOCAL_GET as u8,
                                    0,
                                    EXPR_IF as u8,
                                    VOID_CODE,
                                    EXPR_BR as u8,
                                    0,
                                    EXPR_ELSE as u8,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_RETURN as u8,
                                    EXPR_END as u8,
                                    EXPR_I32_CONST as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                ];
                                &raw const t
                            } as *const u8,
                            __size: 13,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_3 = [
                                    WasmCodeRange::with_start(0, 4),
                                    WasmCodeRange::with_start(5, 6),
                                    WasmCodeRange::with_start(7, 7),
                                    WasmCodeRange::with_start(8, 10),
                                    WasmCodeRange::with_start(11, 11),
                                    WasmCodeRange::with_start(12, 14),
                                ];
                                &raw const t_3
                            } as *const WasmCodeRange,
                            __size: 6,
                        },
                    );
                    t_4.live()
                },
                {
                    *t_5.p() = VectorValueTypeAllocator::new();
                    t_5.live()
                },
            );
        }
        // Test with if/else/end without branches.
        // -----------------------------------
        //  func([i32]->[i32])
        //    EXPR_LOCAL_GET, 0,         //  1
        //    EXPR_IF, WASM_VOID,       //  3
        // -----------------------------------
        //      ...wasmI32Const(0),     //  5
        //    EXPR_ELSE,                //  7
        // -----------------------------------
        //      ...wasmI32Const(1),     //  8
        //    EXPR_END,                 // 10
        // -----------------------------------
        //  EXPR_END                    // 11
        // -----------------------------------
        {
            let mut t = rt::room!([u8; 10]);
            rt::temp!(t_2, VectorWasmType);
            let mut t_3 = rt::room!([WasmCodeRange; 4]);
            rt::temp!(t_4, VectorWasmCodeRange);
            rt::temp!(t_5, VectorValueTypeAllocator);
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(
                        t_2.p(),
                        initializer_list::<u8> {
                            __begin: {
                                t = [
                                    EXPR_LOCAL_GET as u8,
                                    0,
                                    EXPR_IF as u8,
                                    I32_CODE,
                                    EXPR_I32_CONST as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_ELSE as u8,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_END as u8,
                                ];
                                &raw const t
                            } as *const u8,
                            __size: 10,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_3 = [
                                    WasmCodeRange::with_start(0, 4),
                                    WasmCodeRange::with_start(5, 7),
                                    WasmCodeRange::with_start(8, 10),
                                    WasmCodeRange::with_start(11, 11),
                                ];
                                &raw const t_3
                            } as *const WasmCodeRange,
                            __size: 4,
                        },
                    );
                    t_4.live()
                },
                {
                    *t_5.p() = VectorValueTypeAllocator::new();
                    t_5.live()
                },
            );
        }
        // Test with br_table.
        // ---------------------------------------------------
        //  func([i32]->[i32])
        //    EXPR_BLOCK, WASM_VOID,                    //  1
        //      EXPR_BLOCK, WASM_VOID,                  //  3
        //        EXPR_BLOCK, WASM_VOID,                //  5
        //          EXPR_BLOCK, WASM_VOID,              //  7
        //            EXPR_BLOCK, WASM_VOID,            //  9
        //              EXPR_LOCAL_GET, 0,               // 11
        //              EXPR_BR_TABLE, 4, 0, 1, 2, 3, 4, // 13
        // ---------------------------------------------------
        //            EXPR_END,                         // 20
        // ---------------------------------------------------
        //            EXPR_LOCAL_GET, 1,                 // 21
        //            EXPR_LOCAL_GET, 2,                 // 23
        //            EXPR_F64_ADD,                      // 25
        //            EXPR_RETURN,                      // 26
        // ---------------------------------------------------
        //          EXPR_END,                           // 27
        // ---------------------------------------------------
        //          EXPR_LOCAL_GET, 1,                   // 28
        //          EXPR_LOCAL_GET, 2,                   // 30
        //          EXPR_F64_SUB,                        // 32
        //          EXPR_RETURN,                        // 33
        // ---------------------------------------------------
        //       EXPR_END,                              // 34
        // ---------------------------------------------------
        //        EXPR_LOCAL_GET, 1,                     // 35
        //        EXPR_LOCAL_GET, 2,                     // 37
        //        EXPR_F64_MUL,                          // 39
        //        EXPR_RETURN,                          // 40
        // ---------------------------------------------------
        //      EXPR_END,                               // 41
        // ---------------------------------------------------
        //      EXPR_LOCAL_GET, 1,                       // 42
        //      EXPR_LOCAL_GET, 2,                       // 44
        //      EXPR_F64_DIV,                            // 46
        //      EXPR_RETURN,                            // 47
        // ---------------------------------------------------
        //    EXPR_END,                                 // 48
        // ---------------------------------------------------
        //    ...wasmF64Const(.0),                      // 49
        //  EXPR_END                                    // 58
        // ---------------------------------------------------
        if D_IDD_SIG_GUARD.begin() {
            {
                let mut t = rt::room!(FixedSizeSignature0ValueType1);
                FixedSizeSignature0::<ValueType>::returns_0_independent_value_type(&raw mut t, WASM_F64);
                FixedSizeSignature0ValueType1::params_independent_value_type(
                    D_IDD_SIG.p(),
                    &raw mut t,
                    WASM_I32,
                    WASM_F64,
                    WASM_F64,
                );
            }
            D_IDD_SIG_GUARD.end();
        }
        {
            let mut t: f64 = 0.0;
            let mut t_2: f64 = 0.0;
            let mut t_3: f64 = 0.0;
            let mut t_4: f64 = 0.0;
            let mut t_5: f64 = 0.0;
            let mut t_6: f64 = 0.0;
            let mut t_7: f64 = 0.0;
            let mut t_8: f64 = 0.0;
            let mut t_9 = rt::room!([u8; 57]);
            rt::temp!(t_10, VectorWasmType);
            let mut t_11 = rt::room!([WasmCodeRange; 11]);
            rt::temp!(t_12, VectorWasmCodeRange);
            rt::temp!(t_13, VectorValueTypeAllocator);
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                t_10.p(),
                initializer_list::<u8> {
                    __begin: {
                        t_9 = [
                            EXPR_BLOCK as u8,
                            VOID_CODE,
                            EXPR_BLOCK as u8,
                            VOID_CODE,
                            EXPR_BLOCK as u8,
                            VOID_CODE,
                            EXPR_BLOCK as u8,
                            VOID_CODE,
                            EXPR_BLOCK as u8,
                            VOID_CODE,
                            EXPR_LOCAL_GET as u8,
                            0,
                            EXPR_BR_TABLE as u8,
                            4,
                            0,
                            1,
                            2,
                            3,
                            4,
                            EXPR_END as u8,
                            EXPR_LOCAL_GET as u8,
                            1,
                            EXPR_LOCAL_GET as u8,
                            2,
                            EXPR_F64_ADD as u8,
                            EXPR_RETURN as u8,
                            EXPR_END as u8,
                            EXPR_LOCAL_GET as u8,
                            1,
                            EXPR_LOCAL_GET as u8,
                            2,
                            EXPR_F64_SUB as u8,
                            EXPR_RETURN as u8,
                            EXPR_END as u8,
                            EXPR_LOCAL_GET as u8,
                            1,
                            EXPR_LOCAL_GET as u8,
                            2,
                            EXPR_F64_MUL as u8,
                            EXPR_RETURN as u8,
                            EXPR_END as u8,
                            EXPR_LOCAL_GET as u8,
                            1,
                            EXPR_LOCAL_GET as u8,
                            2,
                            EXPR_F64_DIV as u8,
                            EXPR_RETURN as u8,
                            EXPR_END as u8,
                            EXPR_F64_CONST as u8,
                            bit_cast::<f64, usize>(&raw const t) as u8,
                            (bit_cast::<f64, usize>(&raw const t_2) >> 8) as u8,
                            (bit_cast::<f64, usize>(&raw const t_3) >> 16) as u8,
                            (bit_cast::<f64, usize>(&raw const t_4) >> 24) as u8,
                            (bit_cast::<f64, usize>(&raw const t_5) >> 32) as u8,
                            (bit_cast::<f64, usize>(&raw const t_6) >> 40) as u8,
                            (bit_cast::<f64, usize>(&raw const t_7) >> 48) as u8,
                            (bit_cast::<f64, usize>(&raw const t_8) >> 56) as u8,
                        ];
                        &raw const t_9
                    } as *const u8,
                    __size: 57,
                },
            );
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                D_IDD_SIG.p() as *const Signature<ValueType>,
                t_10.live(),
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_12.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_11 = [
                                    WasmCodeRange::with_start(0, 19),
                                    WasmCodeRange::with_start(20, 20),
                                    WasmCodeRange::with_start(21, 26),
                                    WasmCodeRange::with_start(27, 27),
                                    WasmCodeRange::with_start(28, 33),
                                    WasmCodeRange::with_start(34, 34),
                                    WasmCodeRange::with_start(35, 40),
                                    WasmCodeRange::with_start(41, 41),
                                    WasmCodeRange::with_start(42, 47),
                                    WasmCodeRange::with_start(48, 48),
                                    WasmCodeRange::with_start(49, 58),
                                ];
                                &raw const t_11
                            } as *const WasmCodeRange,
                            __size: 11,
                        },
                    );
                    t_12.live()
                },
                {
                    *t_13.p() = VectorValueTypeAllocator::new();
                    t_13.live()
                },
            );
        }
        // Test with loop.
        // -----------------------------------
        //  func([i32]->[i32])
        //    ...wasmI32Const(1),         //  3
        //    EXPR_LOCAL_SET, 1,           //  5
        //    EXPR_BLOCK, WASM_VOID,      //  7
        // -------------------------------------
        //      EXPR_LOOP, WASM_VOID,     //  9
        //        EXPR_LOCAL_GET, 0,       // 11
        //        ...wasmI32Const(0),     // 13
        //        EXPR_I32_EQ,             // 15
        //        EXPR_BR_IF, 1,           // 16
        // -------------------------------------
        //        EXPR_LOCAL_GET, 1,       // 18
        //        EXPR_LOCAL_GET, 0,       // 20
        //        EXPR_I32_MUL,            // 22
        //        EXPR_LOCAL_SET, 1,       // 23
        //        EXPR_LOCAL_GET, 0,       // 25
        //        ...wasmI32Const(1),     // 27
        //        EXPR_I32_SUB,            // 29
        //        EXPR_LOCAL_SET, 0,       // 30
        //        EXPR_BR, 0,             // 32
        // -------------------------------------
        //     EXPR_END,                  // 34
        // -------------------------------------
        //   EXPR_END,                    // 35
        // -------------------------------------
        //   EXPR_LOCAL_GET, 1,            // 36
        //  EXPR_END                      // 38
        // -------------------------------------
        {
            let mut t = rt::room!([u8; 35]);
            rt::temp!(t_2, VectorWasmType);
            let mut t_3 = rt::room!([WasmCodeRange; 6]);
            rt::temp!(t_4, VectorWasmCodeRange);
            let mut t_5 = rt::room!([ValueType; 1]);
            rt::temp!(t_6, VectorValueTypeAllocator);
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(
                        t_2.p(),
                        initializer_list::<u8> {
                            __begin: {
                                t = [
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_LOCAL_SET as u8,
                                    1,
                                    EXPR_BLOCK as u8,
                                    VOID_CODE,
                                    EXPR_LOOP as u8,
                                    VOID_CODE,
                                    EXPR_LOCAL_GET as u8,
                                    0,
                                    EXPR_I32_CONST as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_I32_EQ as u8,
                                    EXPR_BR_IF as u8,
                                    1,
                                    EXPR_LOCAL_GET as u8,
                                    1,
                                    EXPR_LOCAL_GET as u8,
                                    0,
                                    EXPR_I32_MUL as u8,
                                    EXPR_LOCAL_SET as u8,
                                    1,
                                    EXPR_LOCAL_GET as u8,
                                    0,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_I32_SUB as u8,
                                    EXPR_LOCAL_SET as u8,
                                    0,
                                    EXPR_BR as u8,
                                    0,
                                    EXPR_END as u8,
                                    EXPR_END as u8,
                                    EXPR_LOCAL_GET as u8,
                                    1,
                                ];
                                &raw const t
                            } as *const u8,
                            __size: 35,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_3 = [
                                    WasmCodeRange::with_start(0, 8),
                                    WasmCodeRange::with_start(9, 17),
                                    WasmCodeRange::with_start(18, 33),
                                    WasmCodeRange::with_start(34, 34),
                                    WasmCodeRange::with_start(35, 35),
                                    WasmCodeRange::with_start(36, 38),
                                ];
                                &raw const t_3
                            } as *const WasmCodeRange,
                            __size: 6,
                        },
                    );
                    t_4.live()
                },
                {
                    VectorValueTypeAllocator::construct_from_initializer_list(
                        t_6.p(),
                        initializer_list::<ValueType> {
                            __begin: {
                                t_5 = [WASM_I32.to_value_type()];
                                &raw const t_5
                            } as *const ValueType,
                            __size: 1,
                        },
                    );
                    t_6.live()
                },
            );
        }
        // Test with br.
        // ------------------------------------
        //  func([i32]->[i32])
        //    EXPR_BLOCK, WASM_VOID,     //  1
        //      EXPR_BLOCK, WASM_VOID,   //  3
        //        EXPR_BR, 0,            //  5
        // ------------------------------------
        //        ...wasmI32Const(0),    //  7
        //        EXPR_RETURN,           //  9
        // ------------------------------------
        //      EXPR_END,                // 10
        // ------------------------------------
        //      ...wasmI32Const(1),      // 11
        //      EXPR_RETURN,             // 13
        // ------------------------------------
        //    EXPR_END,                  // 14
        // ------------------------------------
        //    ...wasmI32Const(-1),       // 15
        //  EXPR_END                     // 21
        // ------------------------------------
        {
            let mut t = rt::room!([u8; 20]);
            rt::temp!(t_2, VectorWasmType);
            let mut t_3 = rt::room!([WasmCodeRange; 6]);
            rt::temp!(t_4, VectorWasmCodeRange);
            rt::temp!(t_5, VectorValueTypeAllocator);
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(
                        t_2.p(),
                        initializer_list::<u8> {
                            __begin: {
                                t = [
                                    EXPR_BLOCK as u8,
                                    VOID_CODE,
                                    EXPR_BLOCK as u8,
                                    VOID_CODE,
                                    EXPR_BR as u8,
                                    0,
                                    EXPR_I32_CONST as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_RETURN as u8,
                                    EXPR_END as u8,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_RETURN as u8,
                                    EXPR_END as u8,
                                    EXPR_I32_CONST as u8,
                                    (255 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                                    (((-1i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                                    (((-1i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                                    (((-1i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                                    ((-1i32 >> 28) & ((1 << 7) - 1)) as u8,
                                ];
                                &raw const t
                            } as *const u8,
                            __size: 20,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_3 = [
                                    WasmCodeRange::with_start(0, 6),
                                    WasmCodeRange::with_start(7, 9),
                                    WasmCodeRange::with_start(10, 10),
                                    WasmCodeRange::with_start(11, 13),
                                    WasmCodeRange::with_start(14, 14),
                                    WasmCodeRange::with_start(15, 21),
                                ];
                                &raw const t_3
                            } as *const WasmCodeRange,
                            __size: 6,
                        },
                    );
                    t_4.live()
                },
                {
                    *t_5.p() = VectorValueTypeAllocator::new();
                    t_5.live()
                },
            );
        }
        // Test with Ref branch.
        // -------------------------------------------
        //  func([i32]->[i32])
        //    EXPR_BLOCK, WASM_VOID,            //  1
        //      EXPR_REF_NULL, array_type_index, //  3
        //      EXPR_BR_ON_NULL, 0,               //  5
        // -------------------------------------------
        //      ...wasmI32Const(1),             //  7
        //      EXPR_RETURN,                    //  9
        // -------------------------------------------
        //    EXPR_END,                         // 10
        // -------------------------------------------
        //    ...wasmI32Const(0),               // 11
        //  EXPR_END                            // 13
        // -------------------------------------------
        // mutability
        // is_final
        let array_type_index = WasmModuleBuilder::add_array_type(
            &raw mut (*this).base.builder,
            Zone::make::<ArrayType>(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                ArrayType::new(WASM_I32.to_value_type(), false, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
            ),
            false,
            NO_SUPER_TYPE,
        );
        {
            let mut t = rt::room!([u8; 12]);
            rt::temp!(t_2, VectorWasmType);
            let mut t_3 = rt::room!([WasmCodeRange; 4]);
            rt::temp!(t_4, VectorWasmCodeRange);
            rt::temp!(t_5, VectorValueTypeAllocator);
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_v(),
                {
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(
                        t_2.p(),
                        initializer_list::<u8> {
                            __begin: {
                                t = [
                                    EXPR_BLOCK as u8,
                                    VOID_CODE,
                                    EXPR_REF_NULL as u8,
                                    to_byte_module_type_index(array_type_index),
                                    EXPR_BR_ON_NULL as u8,
                                    0,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_RETURN as u8,
                                    EXPR_END as u8,
                                    EXPR_I32_CONST as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                ];
                                &raw const t
                            } as *const u8,
                            __size: 12,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_3 = [
                                    WasmCodeRange::with_start(0, 6),
                                    WasmCodeRange::with_start(7, 9),
                                    WasmCodeRange::with_start(10, 10),
                                    WasmCodeRange::with_start(11, 13),
                                ];
                                &raw const t_3
                            } as *const WasmCodeRange,
                            __size: 4,
                        },
                    );
                    t_4.live()
                },
                {
                    *t_5.p() = VectorValueTypeAllocator::new();
                    t_5.live()
                },
            );
        }
        // Test with nested legacy try/catch.
        // -----------------------------------------
        //  func([i32]->[i32])
        //    EXPR_TRY, WASM_I32,             //  3
        //      ...wasmF32Const(3.14),        //  5
        //      ...wasmF32Const(3.14),        // 10
        //      EXPR_TRY, WASM_I32,           // 15
        //        ...wasmI32Const(1),         // 17
        //        EXPR_THROW, except,         // 19
        // -----------------------------------------
        //      EXPR_CATCH, except,           // 21
        // -----------------------------------------
        //        EXPR_TRY, WASM_I32,         // 23
        //          ...wasmI32Const(2),       // 25
        //        EXPR_END,                   // 27
        // -----------------------------------------
        //      EXPR_CATCH_ALL,                // 28
        // -----------------------------------------
        //        ...wasmI32Const(3),         // 29
        //      EXPR_END,                     // 31
        // -----------------------------------------
        //      EXPR_LOCAL_SET, 0,             // 32
        //      EXPR_F32_NE,                   // 34
        //      EXPR_DROP,                    // 35
        //      EXPR_LOCAL_GET, 0,             // 36
        //    EXPR_END,                       // 38
        //  EXPR_END                          // 39
        // -----------------------------------------

        let tag = WasmModuleBuilder::add_tag(&raw mut (*this).base.builder, TestSignatures::v_v()) as u8;
        {
            let mut t = rt::room!(f32);
            let mut t_2 = rt::room!(f32);
            let mut t_3 = rt::room!(f32);
            let mut t_4 = rt::room!(f32);
            let mut t_5 = rt::room!(f32);
            let mut t_6 = rt::room!(f32);
            let mut t_7 = rt::room!(f32);
            let mut t_8 = rt::room!(f32);
            let mut t_9 = rt::room!([u8; 36]);
            rt::temp!(t_10, VectorWasmType);
            let mut t_11 = rt::room!([WasmCodeRange; 7]);
            rt::temp!(t_12, VectorWasmCodeRange);
            let mut t_13 = rt::room!([ValueType; 1]);
            rt::temp!(t_14, VectorValueTypeAllocator);
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_v(),
                {
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(
                        t_10.p(),
                        initializer_list::<u8> {
                            __begin: {
                                t = 3.14f64 as f32;
                                t_9 = [
                                    EXPR_TRY as u8,
                                    I32_CODE,
                                    EXPR_F32_CONST as u8,
                                    bit_cast::<f32, i32>(&raw const t) as u8,
                                    (bit_cast::<f32, u32>({
                                        t_2 = 3.14f64 as f32;
                                        &raw const t_2
                                    }) >> 8) as u8,
                                    (bit_cast::<f32, u32>({
                                        t_3 = 3.14f64 as f32;
                                        &raw const t_3
                                    }) >> 16) as u8,
                                    (bit_cast::<f32, u32>({
                                        t_4 = 3.14f64 as f32;
                                        &raw const t_4
                                    }) >> 24) as u8,
                                    EXPR_F32_CONST as u8,
                                    bit_cast::<f32, i32>({
                                        t_5 = 3.14f64 as f32;
                                        &raw const t_5
                                    }) as u8,
                                    (bit_cast::<f32, u32>({
                                        t_6 = 3.14f64 as f32;
                                        &raw const t_6
                                    }) >> 8) as u8,
                                    (bit_cast::<f32, u32>({
                                        t_7 = 3.14f64 as f32;
                                        &raw const t_7
                                    }) >> 16) as u8,
                                    (bit_cast::<f32, u32>({
                                        t_8 = 3.14f64 as f32;
                                        &raw const t_8
                                    }) >> 24) as u8,
                                    EXPR_TRY as u8,
                                    I32_CODE,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_THROW as u8,
                                    tag,
                                    EXPR_CATCH as u8,
                                    tag,
                                    EXPR_TRY as u8,
                                    I32_CODE,
                                    EXPR_I32_CONST as u8,
                                    2 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_END as u8,
                                    EXPR_CATCH_ALL as u8,
                                    EXPR_I32_CONST as u8,
                                    3 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_END as u8,
                                    EXPR_LOCAL_SET as u8,
                                    0,
                                    EXPR_F32_NE as u8,
                                    EXPR_DROP as u8,
                                    EXPR_LOCAL_GET as u8,
                                    0,
                                    EXPR_END as u8,
                                ];
                                &raw const t_9
                            } as *const u8,
                            __size: 36,
                        },
                    );
                    t_10.live()
                },
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_12.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_11 = [
                                    WasmCodeRange::with_start(0, 20),
                                    WasmCodeRange::with_start(21, 22),
                                    WasmCodeRange::with_start(23, 27),
                                    WasmCodeRange::with_start(28, 28),
                                    WasmCodeRange::with_start(29, 31),
                                    WasmCodeRange::with_start(32, 38),
                                    WasmCodeRange::with_start(39, 39),
                                ];
                                &raw const t_11
                            } as *const WasmCodeRange,
                            __size: 7,
                        },
                    );
                    t_12.live()
                },
                {
                    VectorValueTypeAllocator::construct_from_initializer_list(
                        t_14.p(),
                        initializer_list::<ValueType> {
                            __begin: {
                                t_13 = [WASM_I32.to_value_type()];
                                &raw const t_13
                            } as *const ValueType,
                            __size: 1,
                        },
                    );
                    t_14.live()
                },
            );
        }
        // Test with nested legacy try/catch with no throw.
        // -----------------------------------------
        //  func([i32]->[i32])
        //    EXPR_TRY, WASM_I32,             //  1
        //      ...wasmF32Const(3.14),        //  3
        //      ...wasmF32Const(3.14),        //  8
        //      EXPR_TRY, WASM_I32,           // 13
        //        ...wasmI32Const(1),         // 15
        //      EXPR_CATCH, except,           // 17
        // -----------------------------------------
        //        EXPR_TRY, WASM_I32,         // 19
        //          ...wasmI32Const(2),       // 21
        //        EXPR_END,                   // 23
        // -----------------------------------------
        //      EXPR_CATCH_ALL,                // 24
        // -----------------------------------------
        //        ...wasmI32Const(3),         // 25
        //      EXPR_END,                     // 27
        // -----------------------------------------
        //      EXPR_DROP,                    // 28
        //      EXPR_F32_NE,                   // 29
        //    EXPR_END,                       // 30
        // -----------------------------------------
        //  EXPR_END                          // 31
        // -----------------------------------------
        {
            let mut t = rt::room!(f32);
            let mut t_2 = rt::room!(f32);
            let mut t_3 = rt::room!(f32);
            let mut t_4 = rt::room!(f32);
            let mut t_5 = rt::room!(f32);
            let mut t_6 = rt::room!(f32);
            let mut t_7 = rt::room!(f32);
            let mut t_8 = rt::room!(f32);
            let mut t_9 = rt::room!([u8; 30]);
            rt::temp!(t_10, VectorWasmType);
            let mut t_11 = rt::room!([WasmCodeRange; 6]);
            rt::temp!(t_12, VectorWasmCodeRange);
            rt::temp!(t_13, VectorValueTypeAllocator);
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_v(),
                {
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(
                        t_10.p(),
                        initializer_list::<u8> {
                            __begin: {
                                t = 3.14f64 as f32;
                                t_9 = [
                                    EXPR_TRY as u8,
                                    I32_CODE,
                                    EXPR_F32_CONST as u8,
                                    bit_cast::<f32, i32>(&raw const t) as u8,
                                    (bit_cast::<f32, u32>({
                                        t_2 = 3.14f64 as f32;
                                        &raw const t_2
                                    }) >> 8) as u8,
                                    (bit_cast::<f32, u32>({
                                        t_3 = 3.14f64 as f32;
                                        &raw const t_3
                                    }) >> 16) as u8,
                                    (bit_cast::<f32, u32>({
                                        t_4 = 3.14f64 as f32;
                                        &raw const t_4
                                    }) >> 24) as u8,
                                    EXPR_F32_CONST as u8,
                                    bit_cast::<f32, i32>({
                                        t_5 = 3.14f64 as f32;
                                        &raw const t_5
                                    }) as u8,
                                    (bit_cast::<f32, u32>({
                                        t_6 = 3.14f64 as f32;
                                        &raw const t_6
                                    }) >> 8) as u8,
                                    (bit_cast::<f32, u32>({
                                        t_7 = 3.14f64 as f32;
                                        &raw const t_7
                                    }) >> 16) as u8,
                                    (bit_cast::<f32, u32>({
                                        t_8 = 3.14f64 as f32;
                                        &raw const t_8
                                    }) >> 24) as u8,
                                    EXPR_TRY as u8,
                                    I32_CODE,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_CATCH as u8,
                                    tag,
                                    EXPR_TRY as u8,
                                    I32_CODE,
                                    EXPR_I32_CONST as u8,
                                    2 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_END as u8,
                                    EXPR_CATCH_ALL as u8,
                                    EXPR_I32_CONST as u8,
                                    3 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_END as u8,
                                    EXPR_DROP as u8,
                                    EXPR_F32_NE as u8,
                                    EXPR_END as u8,
                                ];
                                &raw const t_9
                            } as *const u8,
                            __size: 30,
                        },
                    );
                    t_10.live()
                },
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_12.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_11 = [
                                    WasmCodeRange::with_start(0, 18),
                                    WasmCodeRange::with_start(19, 23),
                                    WasmCodeRange::with_start(24, 24),
                                    WasmCodeRange::with_start(25, 27),
                                    WasmCodeRange::with_start(28, 30),
                                    WasmCodeRange::with_start(31, 31),
                                ];
                                &raw const t_11
                            } as *const WasmCodeRange,
                            __size: 6,
                        },
                    );
                    t_12.live()
                },
                {
                    *t_13.p() = VectorValueTypeAllocator::new();
                    t_13.live()
                },
            );
        }
        // Test with new exception handling with no throw.
        // -----------------------------------------
        //  func([i32]->[i32])
        //      EXPR_BLOCK, WASM_VOID,        //  1
        //        EXPR_TRY_TABLE, WASM_I32, 1, //  3
        //        kCatchNoRef, except, 0,
        //          EXPR_LOCAL_GET, 0,         //  9
        //          EXPR_I32_EQZ,              // 11
        //          EXPR_IF, WASM_VOID,       // 12
        // -----------------------------------------
        //            EXPR_I32_CONST, 23,      // 14
        //            EXPR_BR, 1,             // 16
        // -----------------------------------------
        //          EXPR_END,                 // 18
        // -----------------------------------------
        //          EXPR_I32_CONST, 42,        // 19
        //        EXPR_END,                   // 21
        // -----------------------------------------
        //        EXPR_RETURN,                // 22
        // -----------------------------------------
        //      EXPR_END,                     // 23
        // -----------------------------------------
        //      EXPR_I32_CONST, 23             // 24
        //  EXPR_END                          // 26
        // -----------------------------------------
        {
            let mut t = rt::room!([u8; 25]);
            rt::temp!(t_2, VectorWasmType);
            let mut t_3 = rt::room!([WasmCodeRange; 7]);
            rt::temp!(t_4, VectorWasmCodeRange);
            rt::temp!(t_5, VectorValueTypeAllocator);
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(
                        t_2.p(),
                        initializer_list::<u8> {
                            __begin: {
                                t = [
                                    EXPR_BLOCK as u8,
                                    VOID_CODE,
                                    EXPR_TRY_TABLE as u8,
                                    I32_CODE,
                                    u32v_1!(),
                                    CATCH,
                                    tag,
                                    u32v_1_3!(),
                                    EXPR_LOCAL_GET as u8,
                                    0,
                                    EXPR_I32_EQZ as u8,
                                    EXPR_IF as u8,
                                    VOID_CODE,
                                    EXPR_I32_CONST as u8,
                                    23 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_BR as u8,
                                    1,
                                    EXPR_END as u8,
                                    EXPR_I32_CONST as u8,
                                    42 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_END as u8,
                                    EXPR_RETURN as u8,
                                    EXPR_END as u8,
                                    EXPR_I32_CONST as u8,
                                    23 & (1u8 << 7).wrapping_sub(1),
                                ];
                                &raw const t
                            } as *const u8,
                            __size: 25,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_3 = [
                                    WasmCodeRange::with_start(0, 13),
                                    WasmCodeRange::with_start(14, 17),
                                    WasmCodeRange::with_start(18, 18),
                                    WasmCodeRange::with_start(19, 21),
                                    WasmCodeRange::with_start(22, 22),
                                    WasmCodeRange::with_start(23, 23),
                                    WasmCodeRange::with_start(24, 26),
                                ];
                                &raw const t_3
                            } as *const WasmCodeRange,
                            __size: 7,
                        },
                    );
                    t_4.live()
                },
                {
                    *t_5.p() = VectorValueTypeAllocator::new();
                    t_5.live()
                },
            );
        }
        // Test with new exception handling.
        // ------------------------------------------------------------
        //  func([i32]->[i32])
        //    EXPR_BLOCK, WASM_VOID,                            //  1
        //      EXPR_TRY_TABLE, WASM_I32, 1, CATCH, except, 0,  //  3
        //        EXPR_LOCAL_GET, 0,                             //  9
        //        EXPR_I32_EQZ,                                  // 11
        //        EXPR_IF, WASM_VOID,                           // 12
        // -----------------------------------------------------------
        //          EXPR_THROW, except,                         // 14
        // -----------------------------------------------------------
        //        EXPR_END,                                     // 16
        // -----------------------------------------------------------
        //        EXPR_I32_CONST, 42,                            // 17
        //      EXPR_END,                                       // 19
        // ------------------------------------------------------------
        //      EXPR_BR, 1,                                     // 20
        // -----------------------------------------------------------
        //    EXPR_END,                                         // 22
        // -----------------------------------------------------------
        //    EXPR_I32_CONST, 23                                 // 23
        //  EXPR_END                                            // 25
        // -----------------------------------------------------------
        {
            let mut t = rt::room!([u8; 24]);
            rt::temp!(t_2, VectorWasmType);
            let mut t_3 = rt::room!([WasmCodeRange; 7]);
            rt::temp!(t_4, VectorWasmCodeRange);
            rt::temp!(t_5, VectorValueTypeAllocator);
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::i_i(),
                {
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(
                        t_2.p(),
                        initializer_list::<u8> {
                            __begin: {
                                t = [
                                    EXPR_BLOCK as u8,
                                    VOID_CODE,
                                    EXPR_TRY_TABLE as u8,
                                    I32_CODE,
                                    u32v_1!(),
                                    CATCH,
                                    tag,
                                    u32v_1_3!(),
                                    EXPR_LOCAL_GET as u8,
                                    0,
                                    EXPR_I32_EQZ as u8,
                                    EXPR_IF as u8,
                                    VOID_CODE,
                                    EXPR_THROW as u8,
                                    tag,
                                    EXPR_END as u8,
                                    EXPR_I32_CONST as u8,
                                    42 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_END as u8,
                                    EXPR_BR as u8,
                                    1,
                                    EXPR_END as u8,
                                    EXPR_I32_CONST as u8,
                                    23 & (1u8 << 7).wrapping_sub(1),
                                ];
                                &raw const t
                            } as *const u8,
                            __size: 24,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_3 = [
                                    WasmCodeRange::with_start(0, 13),
                                    WasmCodeRange::with_start(14, 15),
                                    WasmCodeRange::with_start(16, 16),
                                    WasmCodeRange::with_start(17, 19),
                                    WasmCodeRange::with_start(20, 21),
                                    WasmCodeRange::with_start(22, 22),
                                    WasmCodeRange::with_start(23, 25),
                                ];
                                &raw const t_3
                            } as *const WasmCodeRange,
                            __size: 7,
                        },
                    );
                    t_4.live()
                },
                {
                    *t_5.p() = VectorValueTypeAllocator::new();
                    t_5.live()
                },
            );
        }
        // Test with complex code.
        // ------------------------------------------
        //  func([i32]->[i32])
        //    EXPR_LOCAL_GET, 0,               //  3
        //    EXPR_IF, WASM_VOID,             //  5
        // -----------------------------------------
        //      EXPR_I32_CONST, 5,             //  7
        //      EXPR_LOCAL_SET, 1,             //  9
        //      EXPR_LOCAL_GET, 0,             // 11
        //      EXPR_IF, WASM_VOID,           // 13
        // -----------------------------------------
        //        EXPR_LOOP, WASM_VOID,       // 15
        //          EXPR_BLOCK, 0,            // 17
        //            EXPR_LOCAL_GET, 0,       // 19
        //            EXPR_IF, WASM_VOID,     // 21
        // -----------------------------------------
        //              ...wasmI32Const(1),   // 23
        //              EXPR_DROP,            // 25
        //              EXPR_BR, 1,           // 26
        // -----------------------------------------
        //            EXPR_END,               // 28
        // -----------------------------------------
        //            EXPR_LOCAL_GET, 1,       // 29
        //            EXPR_BR_IF, 0,           // 31
        // -----------------------------------------
        //            ...wasmI32Const(1),     // 33
        //            EXPR_DROP,              // 35
        //          EXPR_END,                 // 36
        // -----------------------------------------
        //          EXPR_LOCAL_GET, 1,         // 37
        //          ...wasmI32Const(1),       // 39
        //          EXPR_I32_SUB,              // 41
        //          EXPR_LOCAL_TEE, 1,         // 42
        //          ...wasmI32Const(0),       // 44
        //          EXPR_I32_NE,               // 46
        //          EXPR_BR_IF, 0,             // 47
        // -----------------------------------------
        //          ...wasmI32Const(1),       // 49
        //          EXPR_DROP,                // 51
        //        EXPR_END,                   // 52
        // -----------------------------------------
        //        ...wasmI32Const(1),         // 53
        //        EXPR_DROP,                  // 55
        //      EXPR_END,                     // 56
        // -----------------------------------------
        //      ...wasmI32Const(1),           // 57
        //      EXPR_DROP,                    // 59
        //    EXPR_ELSE,                      // 60
        // -----------------------------------------
        //      ...wasmI32Const(1),           // 61
        //      ...wasmI32Const(2),           // 63
        //      EXPR_I32_ADD,                  // 65
        //      EXPR_DROP,                    // 66
        //    EXPR_END,                       // 67
        //  EXPR_END                          // 68
        // -----------------------------------------
        {
            let mut t = rt::room!([u8; 65]);
            rt::temp!(t_2, VectorWasmType);
            let mut t_3 = rt::room!([WasmCodeRange; 13]);
            rt::temp!(t_4, VectorWasmCodeRange);
            let mut t_5 = rt::room!([ValueType; 1]);
            rt::temp!(t_6, VectorValueTypeAllocator);
            WasmBasicBlockCalculatorTest::test_function(
                this as *mut WasmBasicBlockCalculatorTest,
                TestSignatures::v_i(),
                {
                    VectorWasmType::construct_from_initializer_list_initializer_list_2(
                        t_2.p(),
                        initializer_list::<u8> {
                            __begin: {
                                t = [
                                    EXPR_LOCAL_GET as u8,
                                    0,
                                    EXPR_IF as u8,
                                    VOID_CODE,
                                    EXPR_I32_CONST as u8,
                                    5 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_LOCAL_SET as u8,
                                    1,
                                    EXPR_LOCAL_GET as u8,
                                    0,
                                    EXPR_IF as u8,
                                    VOID_CODE,
                                    EXPR_LOOP as u8,
                                    VOID_CODE,
                                    EXPR_BLOCK as u8,
                                    VOID_CODE,
                                    EXPR_LOCAL_GET as u8,
                                    0,
                                    EXPR_IF as u8,
                                    VOID_CODE,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_DROP as u8,
                                    EXPR_BR as u8,
                                    1,
                                    EXPR_END as u8,
                                    EXPR_LOCAL_GET as u8,
                                    1,
                                    EXPR_BR_IF as u8,
                                    0,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_DROP as u8,
                                    EXPR_END as u8,
                                    EXPR_LOCAL_GET as u8,
                                    1,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_I32_SUB as u8,
                                    EXPR_LOCAL_TEE as u8,
                                    1,
                                    EXPR_I32_CONST as u8,
                                    0 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_I32_NE as u8,
                                    EXPR_BR_IF as u8,
                                    0,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_DROP as u8,
                                    EXPR_END as u8,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_DROP as u8,
                                    EXPR_END as u8,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_DROP as u8,
                                    EXPR_ELSE as u8,
                                    EXPR_I32_CONST as u8,
                                    1 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_I32_CONST as u8,
                                    2 & (1u8 << 7).wrapping_sub(1),
                                    EXPR_I32_ADD as u8,
                                    EXPR_DROP as u8,
                                    EXPR_END as u8,
                                ];
                                &raw const t
                            } as *const u8,
                            __size: 65,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorWasmCodeRange::construct_from_initializer_list(
                        t_4.p(),
                        initializer_list::<WasmCodeRange> {
                            __begin: {
                                t_3 = [
                                    WasmCodeRange::with_start(0, 6),
                                    WasmCodeRange::with_start(7, 14),
                                    WasmCodeRange::with_start(15, 22),
                                    WasmCodeRange::with_start(23, 27),
                                    WasmCodeRange::with_start(28, 28),
                                    WasmCodeRange::with_start(29, 32),
                                    WasmCodeRange::with_start(33, 36),
                                    WasmCodeRange::with_start(37, 48),
                                    WasmCodeRange::with_start(49, 52),
                                    WasmCodeRange::with_start(53, 56),
                                    WasmCodeRange::with_start(57, 60),
                                    WasmCodeRange::with_start(61, 67),
                                    WasmCodeRange::with_start(68, 68),
                                ];
                                &raw const t_3
                            } as *const WasmCodeRange,
                            __size: 13,
                        },
                    );
                    t_4.live()
                },
                {
                    VectorValueTypeAllocator::construct_from_initializer_list(
                        t_6.p(),
                        initializer_list::<ValueType> {
                            __begin: {
                                t_5 = [WASM_I32.to_value_type()];
                                &raw const t_5
                            } as *const ValueType,
                            __size: 1,
                        },
                    );
                    t_6.live()
                },
            );
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"WasmBasicBlockCalculatorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TestBasicBlockCalculator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_basic_block_calculator_test(),
            SuiteApiResolver::<WasmBasicBlockCalculatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/basic-block-calculator-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver::<WasmBasicBlockCalculatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/basic-block-calculator-unittest.cc".as_ptr(),
                116,
            ),
            UniquePtrWasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest>>(TestFactoryImplVtable::<WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest>::new_wasm_basic_block_calculator_test_test_basic_block_calculator_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Test with br_table.
/// ---------------------------------------------------
///  func([i32]->[i32])
///    EXPR_BLOCK, WASM_VOID,                    //  1
///      EXPR_BLOCK, WASM_VOID,                  //  3
///        EXPR_BLOCK, WASM_VOID,                //  5
///          EXPR_BLOCK, WASM_VOID,              //  7
///            EXPR_BLOCK, WASM_VOID,            //  9
///              EXPR_LOCAL_GET, 0,               // 11
///              EXPR_BR_TABLE, 4, 0, 1, 2, 3, 4, // 13
/// ---------------------------------------------------
///            EXPR_END,                         // 20
/// ---------------------------------------------------
///            EXPR_LOCAL_GET, 1,                 // 21
///            EXPR_LOCAL_GET, 2,                 // 23
///            EXPR_F64_ADD,                      // 25
///            EXPR_RETURN,                      // 26
/// ---------------------------------------------------
///          EXPR_END,                           // 27
/// ---------------------------------------------------
///          EXPR_LOCAL_GET, 1,                   // 28
///          EXPR_LOCAL_GET, 2,                   // 30
///          EXPR_F64_SUB,                        // 32
///          EXPR_RETURN,                        // 33
/// ---------------------------------------------------
///       EXPR_END,                              // 34
/// ---------------------------------------------------
///        EXPR_LOCAL_GET, 1,                     // 35
///        EXPR_LOCAL_GET, 2,                     // 37
///        EXPR_F64_MUL,                          // 39
///        EXPR_RETURN,                          // 40
/// ---------------------------------------------------
///      EXPR_END,                               // 41
/// ---------------------------------------------------
///      EXPR_LOCAL_GET, 1,                       // 42
///      EXPR_LOCAL_GET, 2,                       // 44
///      EXPR_F64_DIV,                            // 46
///      EXPR_RETURN,                            // 47
/// ---------------------------------------------------
///    EXPR_END,                                 // 48
/// ---------------------------------------------------
///    ...wasmF64Const(.0),                      // 49
///  EXPR_END                                    // 58
/// ---------------------------------------------------
pub static D_IDD_SIG: rt::Global<FixedSizeSignature3ValueType> = rt::Global::zeroed();

pub static D_IDD_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmBasicBlockCalculatorTest::construct(this as *mut WasmBasicBlockCalculatorTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_BASIC_BLOCK_CALCULATOR_TEST_TEST_BASIC_BLOCK_CALCULATOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmBasicBlockCalculatorTest::destroy(this as *mut WasmBasicBlockCalculatorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTestVtable {
    pub destroy: unsafe fn(*mut WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest),
    pub delete: unsafe fn(*mut WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest),
    pub set_up: unsafe fn(*mut WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest),
    pub tear_down: unsafe fn(*mut WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest),
    pub test_body: unsafe fn(*mut WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest),
    pub setup:
        unsafe fn(*mut WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_BASIC_BLOCK_CALCULATOR_TEST_TEST_BASIC_BLOCK_CALCULATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTestVtable {
        destroy: WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest::destroy,
        delete: |p0| unsafe {
            WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
