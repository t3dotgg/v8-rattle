// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/fuzzer-steps-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrFuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest, UniquePtrFuzzerStepsTestFuzzerStepsPrefixedOpcodeTest,
    allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::string;
use crate::src::base::logging::{cmp_eq_impl_i32_2, v8_fatal};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::wasm::wasm_constants::WASM_PAGE_SIZE;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::{EXPR_DROP, EXPR_I32_CONST, EXPR_MEMORY_COPY, EXPR_MEMORY_GROW, NUMERIC_PREFIX};
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner0, TestingModuleBuilder, WasmRunnerBase, test_execution_tier,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner0};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest {
    pub base: WasmExecutionTestBase,
}

impl FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = WasmRunner0::<u32>::construct(test_execution_tier::LIFTOFF_FOR_FUZZING));
        // Entry: 16. memory_copy: 1000. Constant: 1. Total: 1017.
        TestingModuleBuilder::add_memory(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            WASM_PAGE_SIZE as u32,
            SharedFlag::new(false),
            AddressType::I32,
            optional::<usize>::new_2(),
        );
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::of(&[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                NUMERIC_PREFIX as u8,
                EXPR_MEMORY_COPY as u8,
                0,
                0,
                EXPR_I32_CONST as u8,
                42 & (1u8 << 7).wrapping_sub(1),
            ]),
        );
        // 1. Run which does not trap.
        CommonWasmRunner0::<u32>::set_max_steps(r as *mut CommonWasmRunner0<u32>, 2000);
        let _cmp = cmp_eq_impl_i32_2(42, CommonWasmRunner0::<u32>::call(r as *mut CommonWasmRunner0<u32>));
        rt::check!(_cmp, v8_fatal, c"42 == r.Call()");
        // 2. Run which should trap.
        CommonWasmRunner0::<u32>::set_max_steps(r as *mut CommonWasmRunner0<u32>, 500);
        CommonWasmRunner0::<u32>::check_call_via_js_traps(r as *mut CommonWasmRunner0<u32>);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FuzzerStepsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FuzzerStepsPrefixedOpcode".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 14)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(), 14), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(), 14), UniquePtrFuzzerStepsTestFuzzerStepsPrefixedOpcodeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest>, UniquePtrFuzzerStepsTestFuzzerStepsPrefixedOpcodeTest>(TestFactoryImpl::<FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest>::new_fuzzer_steps_test_fuzzer_steps_prefixed_opcode_test())).0) as *mut TestFactoryBase)
    };
}

impl FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(FUZZER_STEPS_TEST_FUZZER_STEPS_PREFIXED_OPCODE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerStepsTestFuzzerStepsPrefixedOpcodeTestVtable {
    pub destroy: unsafe fn(*mut FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest),
    pub delete: unsafe fn(*mut FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest),
    pub set_up: unsafe fn(*mut FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest),
    pub tear_down: unsafe fn(*mut FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest),
    pub test_body: unsafe fn(*mut FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest),
    pub setup: unsafe fn(*mut FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUZZER_STEPS_TEST_FUZZER_STEPS_PREFIXED_OPCODE_TEST_VTABLE: rt::Const<(
    rt::VTable<FuzzerStepsTestFuzzerStepsPrefixedOpcodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuzzerStepsTestFuzzerStepsPrefixedOpcodeTestVtable {
        destroy: FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest::destroy,
        delete: |p0| unsafe {
            FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest {
    pub base: WasmExecutionTestBase,
}

impl FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(r = WasmRunner0::<u32>::construct(test_execution_tier::LIFTOFF_FOR_FUZZING));
        // Entry: 16. memory_grow: 10000. Constant: 1. Total: 10017.
        TestingModuleBuilder::add_memory(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            WASM_PAGE_SIZE as u32,
            SharedFlag::new(false),
            AddressType::I32,
            optional::<usize>::new_2(),
        );
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::of(&[
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_MEMORY_GROW as u8,
                0,
                EXPR_DROP as u8,
                EXPR_I32_CONST as u8,
                42 & (1u8 << 7).wrapping_sub(1),
            ]),
        );
        // 1. Run which does not trap.
        CommonWasmRunner0::<u32>::set_max_steps(r as *mut CommonWasmRunner0<u32>, 20000);
        let _cmp = cmp_eq_impl_i32_2(42, CommonWasmRunner0::<u32>::call(r as *mut CommonWasmRunner0<u32>));
        rt::check!(_cmp, v8_fatal, c"42 == r.Call()");
        // 2. Run which should trap.
        CommonWasmRunner0::<u32>::set_max_steps(r as *mut CommonWasmRunner0<u32>, 5000);
        CommonWasmRunner0::<u32>::check_call_via_js_traps(r as *mut CommonWasmRunner0<u32>);
    }
}

pub static FUZZER_STEPS_TEST_FUZZER_STEPS_NON_PREFIXED_OPCODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_fuzzer_steps_test_fuzzer_steps_non_prefixed_opcode_test_test_info() {
    *FUZZER_STEPS_TEST_FUZZER_STEPS_NON_PREFIXED_OPCODE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"FuzzerStepsTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FuzzerStepsNonPrefixedOpcode".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 31)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(), 31), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".as_ptr(), 31), UniquePtrFuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest>, UniquePtrFuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest>(TestFactoryImpl::<FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest>::new_fuzzer_steps_test_fuzzer_steps_non_prefixed_opcode_test())).0) as *mut TestFactoryBase)
    };
}

impl FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(FUZZER_STEPS_TEST_FUZZER_STEPS_NON_PREFIXED_OPCODE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTestVtable {
    pub destroy: unsafe fn(*mut FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest),
    pub delete: unsafe fn(*mut FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest),
    pub set_up: unsafe fn(*mut FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest),
    pub tear_down: unsafe fn(*mut FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest),
    pub test_body: unsafe fn(*mut FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest),
    pub setup: unsafe fn(*mut FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUZZER_STEPS_TEST_FUZZER_STEPS_NON_PREFIXED_OPCODE_TEST_VTABLE: rt::Const<(
    rt::VTable<FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTestVtable {
        destroy: FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest::destroy,
        delete: |p0| unsafe {
            FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
