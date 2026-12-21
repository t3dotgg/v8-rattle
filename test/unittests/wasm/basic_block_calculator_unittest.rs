// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/basic-block-calculator-unittest.cc

use std::ptr;
use crate::include::v8_metrics::RecorderContextId;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrWasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest, allocator, eq_value_ptrrtcvoid, make_unique,
    shared_ptr,
};
use crate::lib::optional::optional_3;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of, unique_copy_of_zone_buffer};
use crate::src::base::vector::Vector;
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0, FunctionSig};
use crate::src::flags::flags::V8_FLAGS;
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
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_opcodes::{
    EXPR_BLOCK, EXPR_BR, EXPR_BR_IF, EXPR_BR_ON_NULL, EXPR_BR_TABLE, EXPR_CATCH, EXPR_CATCH_ALL, EXPR_DROP, EXPR_ELSE,
    EXPR_END, EXPR_F32_CONST, EXPR_F32_NE, EXPR_F64_ADD, EXPR_F64_CONST, EXPR_F64_DIV, EXPR_F64_MUL, EXPR_F64_SUB,
    EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I32_EQ, EXPR_I32_EQZ, EXPR_I32_MUL, EXPR_I32_NE, EXPR_I32_SUB, EXPR_IF,
    EXPR_LOCAL_GET, EXPR_LOCAL_SET, EXPR_LOCAL_TEE, EXPR_LOOP, EXPR_REF_NULL, EXPR_RETURN, EXPR_THROW, EXPR_TRY,
    EXPR_TRY_TABLE, EXPR_UNREACHABLE,
};
use crate::src::wasm::wasm_result::{ErrorThrower, Result};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::{to_byte_module_type_index, u32v_1, u32v_1_3};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_basic_block_calculator_test;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWireBytesStorage {
    pub base: WireBytesStorage,
    pub wire_bytes: UniqueArray<u8>,
}

rt::derives!(TestWireBytesStorage, base: WireBytesStorage);

impl TestWireBytesStorage {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.wire_bytes.destroy();
        WireBytesStorage::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, wire_bytes: Ptr<UniqueArray<u8>>) {
        *self.p().cast::<WireBytesStorage>().m() = WireBytesStorage::new();
        self.m().vptr = Ptr::new(rt::table!(TEST_WIRE_BYTES_STORAGE_VTABLE));
        rt::object!(UniqueArray<u8>, t = unique_copy_of::<UniqueArray<u8>, u8, Ptr<UniqueArray<u8>>>(wire_bytes));
        self.wire_bytes.construct_2(t);
    }

    #[inline]
    pub unsafe fn get_code(&self, ref_: WireBytesRef) -> Vector<u8> {
        Vector::from_span(self.wire_bytes.subspan(ref_.offset() as usize, ref_.length() as usize))
    }

    #[inline]
    pub unsafe fn get_module_bytes(&self) -> optional_3<ModuleWireBytes> {
        optional_3::<ModuleWireBytes>::with_u8(self.wire_bytes.as_span())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWireBytesStorageVtable {
    pub destroy: unsafe fn(*mut TestWireBytesStorage),
    pub delete: unsafe fn(*mut TestWireBytesStorage),
    pub get_code: unsafe fn(*const TestWireBytesStorage, usize) -> Vector<u8>,
    pub get_module_bytes: unsafe fn(*const TestWireBytesStorage) -> optional_3<ModuleWireBytes>,
}

impl rt::Destroy for TestWireBytesStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestWireBytesStorage) { TestWireBytesStorage::destroy(&*this) }
}

pub static TEST_WIRE_BYTES_STORAGE_VTABLE: rt::Const<(rt::VTable<TestWireBytesStorageVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestWireBytesStorageVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_code: |p0, p1| unsafe { (*p0).get_code(rt::same_bytes(p1)) },
            get_module_bytes: |p0| unsafe { (*p0).get_module_bytes() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBasicBlockCalculatorTest {
    pub base: TestWithIsolateAndZone,
    pub builder: WasmModuleBuilder,
}

rt::derives!(WasmBasicBlockCalculatorTest, base: TestWithIsolateAndZone);

impl WasmBasicBlockCalculatorTest {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_BASIC_BLOCK_CALCULATOR_TEST_VTABLE));
        self.builder.destroy();
        TestWithIsolateAndZone::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_BASIC_BLOCK_CALCULATOR_TEST_VTABLE));
        self.builder.construct(self.zone());
    }

    #[inline]
    pub unsafe fn compile_native_module(
        &self,
        module_bytes: Ptr<UniqueArray<u8>>,
        detected_features: Ptr<WasmDetectedFeatures>,
    ) -> shared_ptr<NativeModule> {
        rt::object!(
            Result<shared_ptr<WasmModule>>,
            result = decode_wasm_module(
                WasmEnabledFeatures::all(),
                Vector::from_span(module_bytes.as_span()),
                false,
                detected_features
            )
        );
        check!(result.ok(), c"result.ok()");
        rt::scoped!(
            ErrorThrower,
            thrower = ErrorThrower::new(InternalTestWithIsolate::isolate(self), Ptr::new(rt::EMPTY.as_ptr()))
        );
        let no_compilation_id: i32 = 0;
        let no_profile_information: Ptr<ProfileInformation> = Ptr::null();
        let mut native_module: shared_ptr<NativeModule> = {
            rt::temp!(t, CompileTimeImports);
            rt::temp!(t_2, UniqueArray<u8>);
            compile_to_native_module(
                InternalTestWithIsolate::isolate(self),
                WasmEnabledFeatures::all(),
                *detected_features,
                {
                    *t.p().m() = CompileTimeImports::new();
                    t.live()
                },
                thrower.p(),
                shared_ptr::from_shared_ptr_2(result.value_move()),
                {
                    t_2.p().construct(module_bytes);
                    t_2.live()
                },
                no_compilation_id,
                RecorderContextId::empty(),
                no_profile_information,
            )
        };
        let _native_module = rt::guard(native_module.p());
        check!(!thrower.error(), c"!thrower.error()");
        rt::check!(!eq_value_ptrrtcvoid(native_module, Ptr::null()), v8_fatal, c"(native_module) != nullptr");
        core::mem::forget(_native_module);
        native_module
    }

    #[inline]
    pub unsafe fn do_coverage_results_match_expectations(
        &self,
        result: Vector<WasmCodeRange>,
        expectation: Ptr<vector<WasmCodeRange, allocator<WasmCodeRange>>>,
    ) -> bool {
        if result.size() != expectation.size() {
            return false;
        }
        for i in 0..result.size() {
            if result.index(i).start != expectation.index(i).start || result.index(i).end != expectation.index(i).end {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn test_function(
        &self,
        sig: Ptr<FunctionSig>,
        code_bytes: Ptr<vector<u8, allocator<u8>>>,
        expectations: Ptr<vector<WasmCodeRange, allocator<WasmCodeRange>>>,
        locals: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) {
        let func_index = self.builder.num_declared_functions();
        let func_builder = self.builder.add_function(sig);
        for local_type in rt::values(locals.begin().__i, locals.end().__i) {
            func_builder.add_local(local_type);
        }
        func_builder.emit_code_str(code_bytes.data(), code_bytes.size() as u32);
        func_builder.emit(EXPR_END);
        let mut buffer = ZoneBuffer::new(self.zone(), ZoneBuffer::INITIAL_SIZE);
        self.builder.write_to(buffer.p());
        rt::local!(bytes, UniqueArray<u8>);
        {
            rt::object!(UniqueArray<u8>, t = unique_copy_of_zone_buffer(buffer.p()));
            bytes.construct_2(t);
        }
        let _bytes = rt::guard(bytes);
        rt::object!(wire_bytes_storage = TestWireBytesStorage::construct(bytes));
        let mut detected_features = WasmDetectedFeatures::new();
        rt::scoped!(shared_ptr<NativeModule>, native_module = self.compile_native_module(bytes, detected_features.p()));
        rt::scoped!(CompilationEnv, env = CompilationEnv::for_module(native_module.get()));
        let func = env.module.functions.index(func_index as usize);
        let code = wire_bytes_storage.get_code(func.code);
        let basic_block_calculator = BasicBlockCalculator::new(self.zone(), code);
        basic_block_calculator.compute_basic_blocks();
        let code_ranges = basic_block_calculator.get_code_ranges();
        expect_true_2!(
            self.do_coverage_results_match_expectations(code_ranges, expectations),
            c"../../test/unittests/wasm/basic-block-calculator-unittest.cc",
            c"DoCoverageResultsMatchExpectations(code_ranges, expectations)",
            110
        );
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
        type_info: ptr::null(),
        slots: WasmBasicBlockCalculatorTestVtable {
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
pub struct WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest {
    pub base: WasmBasicBlockCalculatorTest,
}

rt::derives!(WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest, base: WasmBasicBlockCalculatorTest);

impl WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.wasm_allow_mixed_eh_for_testing.set(true);
        let sigs = rt::room!(TestSignatures);
        // Test with simple Wasm code.
        // -----------------------------
        //  func([]->[i32])
        //    ...wasmI32Const(42), // 1
        //    ...wasmI32Const(11), // 3
        //    EXPR_I32_ADD,         // 5
        //  EXPR_END               // 6
        // -----------------------------
        self.test_function(
            TestSignatures::i_v(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    EXPR_I32_CONST as u8,
                    42 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I32_CONST as u8,
                    11 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I32_ADD as u8,
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[WasmCodeRange::with_start(
                    0, 6,
                )])))
                .0,
            ),
            Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
        );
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
        self.test_function(
            TestSignatures::i_v(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    EXPR_UNREACHABLE as u8,
                    EXPR_I32_CONST as u8,
                    42 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I32_CONST as u8,
                    11 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I32_ADD as u8,
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    WasmCodeRange::with_start(0, 1),
                    WasmCodeRange::with_start(2, 7),
                ])))
                .0,
            ),
            Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
        );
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
        self.test_function(
            TestSignatures::i_i(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    WasmCodeRange::with_start(0, 6),
                    WasmCodeRange::with_start(7, 9),
                    WasmCodeRange::with_start(10, 10),
                    WasmCodeRange::with_start(11, 13),
                ])))
                .0,
            ),
            Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
        );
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
        self.test_function(
            TestSignatures::i_i(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    WasmCodeRange::with_start(0, 4),
                    WasmCodeRange::with_start(5, 7),
                    WasmCodeRange::with_start(8, 8),
                    WasmCodeRange::with_start(9, 11),
                ])))
                .0,
            ),
            Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
        );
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
        self.test_function(
            TestSignatures::i_i(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    WasmCodeRange::with_start(0, 4),
                    WasmCodeRange::with_start(5, 7),
                    WasmCodeRange::with_start(8, 8),
                    WasmCodeRange::with_start(9, 11),
                    WasmCodeRange::with_start(12, 12),
                    WasmCodeRange::with_start(13, 19),
                ])))
                .0,
            ),
            Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
        );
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
        self.test_function(
            TestSignatures::i_i(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    WasmCodeRange::with_start(0, 4),
                    WasmCodeRange::with_start(5, 6),
                    WasmCodeRange::with_start(7, 7),
                    WasmCodeRange::with_start(8, 10),
                    WasmCodeRange::with_start(11, 11),
                    WasmCodeRange::with_start(12, 14),
                ])))
                .0,
            ),
            Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
        );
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
        self.test_function(
            TestSignatures::i_i(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    WasmCodeRange::with_start(0, 4),
                    WasmCodeRange::with_start(5, 7),
                    WasmCodeRange::with_start(8, 10),
                    WasmCodeRange::with_start(11, 11),
                ])))
                .0,
            ),
            Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
        );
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
                rt::local!(FixedSizeSignature<ValueType, 1, 0, 1>, mut t = FixedSizeSignature0::<ValueType>::returns_with_return_type(WASM_F64));
                t.params_with_3_param_types(D_IDD_SIG.p(), WASM_I32, WASM_F64, WASM_F64);
            }
            D_IDD_SIG_GUARD.end();
        }
        self.test_function(
            D_IDD_SIG.p().cast(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                    bit_cast::<usize, f64>(Ptr::to(&mut 0.0)) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 0.0)) >> 8) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 0.0)) >> 16) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 0.0)) >> 24) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 0.0)) >> 32) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 0.0)) >> 40) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 0.0)) >> 48) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 0.0)) >> 56) as u8,
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
            Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
        );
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
        self.test_function(
            TestSignatures::i_i(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    WasmCodeRange::with_start(0, 8),
                    WasmCodeRange::with_start(9, 17),
                    WasmCodeRange::with_start(18, 33),
                    WasmCodeRange::with_start(34, 34),
                    WasmCodeRange::with_start(35, 35),
                    WasmCodeRange::with_start(36, 38),
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[WASM_I32.to_value_type()]))).0,
            ),
        );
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
        self.test_function(
            TestSignatures::i_i(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    WasmCodeRange::with_start(0, 6),
                    WasmCodeRange::with_start(7, 9),
                    WasmCodeRange::with_start(10, 10),
                    WasmCodeRange::with_start(11, 13),
                    WasmCodeRange::with_start(14, 14),
                    WasmCodeRange::with_start(15, 21),
                ])))
                .0,
            ),
            Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
        );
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
        let array_type_index = self.builder.add_array_type(
            self.zone().make(ArrayType::new(WASM_I32.to_value_type(), false, SharedFlag::new(false))),
            false,
            NO_SUPER_TYPE,
        );
        self.test_function(
            TestSignatures::i_v(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    WasmCodeRange::with_start(0, 6),
                    WasmCodeRange::with_start(7, 9),
                    WasmCodeRange::with_start(10, 10),
                    WasmCodeRange::with_start(11, 13),
                ])))
                .0,
            ),
            Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
        );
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

        let tag = self.builder.add_tag(TestSignatures::v_v()) as u8;
        self.test_function(
            TestSignatures::i_v(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    EXPR_TRY as u8,
                    I32_CODE,
                    EXPR_F32_CONST as u8,
                    bit_cast::<i32, _>(Ptr::to(&mut (3.14f64 as f32))) as u8,
                    (bit_cast::<u32, _>(Ptr::to(&mut (3.14f64 as f32))) >> 8) as u8,
                    (bit_cast::<u32, _>(Ptr::to(&mut (3.14f64 as f32))) >> 16) as u8,
                    (bit_cast::<u32, _>(Ptr::to(&mut (3.14f64 as f32))) >> 24) as u8,
                    EXPR_F32_CONST as u8,
                    bit_cast::<i32, _>(Ptr::to(&mut (3.14f64 as f32))) as u8,
                    (bit_cast::<u32, _>(Ptr::to(&mut (3.14f64 as f32))) >> 8) as u8,
                    (bit_cast::<u32, _>(Ptr::to(&mut (3.14f64 as f32))) >> 16) as u8,
                    (bit_cast::<u32, _>(Ptr::to(&mut (3.14f64 as f32))) >> 24) as u8,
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
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    WasmCodeRange::with_start(0, 20),
                    WasmCodeRange::with_start(21, 22),
                    WasmCodeRange::with_start(23, 27),
                    WasmCodeRange::with_start(28, 28),
                    WasmCodeRange::with_start(29, 31),
                    WasmCodeRange::with_start(32, 38),
                    WasmCodeRange::with_start(39, 39),
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[WASM_I32.to_value_type()]))).0,
            ),
        );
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
        self.test_function(
            TestSignatures::i_v(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    EXPR_TRY as u8,
                    I32_CODE,
                    EXPR_F32_CONST as u8,
                    bit_cast::<i32, _>(Ptr::to(&mut (3.14f64 as f32))) as u8,
                    (bit_cast::<u32, _>(Ptr::to(&mut (3.14f64 as f32))) >> 8) as u8,
                    (bit_cast::<u32, _>(Ptr::to(&mut (3.14f64 as f32))) >> 16) as u8,
                    (bit_cast::<u32, _>(Ptr::to(&mut (3.14f64 as f32))) >> 24) as u8,
                    EXPR_F32_CONST as u8,
                    bit_cast::<i32, _>(Ptr::to(&mut (3.14f64 as f32))) as u8,
                    (bit_cast::<u32, _>(Ptr::to(&mut (3.14f64 as f32))) >> 8) as u8,
                    (bit_cast::<u32, _>(Ptr::to(&mut (3.14f64 as f32))) >> 16) as u8,
                    (bit_cast::<u32, _>(Ptr::to(&mut (3.14f64 as f32))) >> 24) as u8,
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
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    WasmCodeRange::with_start(0, 18),
                    WasmCodeRange::with_start(19, 23),
                    WasmCodeRange::with_start(24, 24),
                    WasmCodeRange::with_start(25, 27),
                    WasmCodeRange::with_start(28, 30),
                    WasmCodeRange::with_start(31, 31),
                ])))
                .0,
            ),
            Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
        );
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
        self.test_function(
            TestSignatures::i_i(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    WasmCodeRange::with_start(0, 13),
                    WasmCodeRange::with_start(14, 17),
                    WasmCodeRange::with_start(18, 18),
                    WasmCodeRange::with_start(19, 21),
                    WasmCodeRange::with_start(22, 22),
                    WasmCodeRange::with_start(23, 23),
                    WasmCodeRange::with_start(24, 26),
                ])))
                .0,
            ),
            Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
        );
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
        self.test_function(
            TestSignatures::i_i(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    WasmCodeRange::with_start(0, 13),
                    WasmCodeRange::with_start(14, 15),
                    WasmCodeRange::with_start(16, 16),
                    WasmCodeRange::with_start(17, 19),
                    WasmCodeRange::with_start(20, 21),
                    WasmCodeRange::with_start(22, 22),
                    WasmCodeRange::with_start(23, 25),
                ])))
                .0,
            ),
            Ptr::to(&mut rt::scoped(vector::<ValueType, allocator<ValueType>>::new()).0),
        );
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
        self.test_function(
            TestSignatures::v_i(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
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
                ])))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[WASM_I32.to_value_type()]))).0,
            ),
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmBasicBlockCalculatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestBasicBlockCalculator".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/basic-block-calculator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 116)).0), get_type_id_wasm_basic_block_calculator_test(), SuiteApiResolver::<WasmBasicBlockCalculatorTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/basic-block-calculator-unittest.cc".p(), 116), SuiteApiResolver::<WasmBasicBlockCalculatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/basic-block-calculator-unittest.cc".p(), 116), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest>(TestFactoryImpl::<WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest>::new_wasm_basic_block_calculator_test_test_basic_block_calculator_test())).0).release().cast())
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
pub static D_IDD_SIG: rt::Global<FixedSizeSignature<ValueType, 1, 3, 4>> = rt::Global::zeroed();

pub static D_IDD_SIG_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmBasicBlockCalculatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_BASIC_BLOCK_CALCULATOR_TEST_TEST_BASIC_BLOCK_CALCULATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmBasicBlockCalculatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmBasicBlockCalculatorTestTestBasicBlockCalculatorTestVtable {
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
