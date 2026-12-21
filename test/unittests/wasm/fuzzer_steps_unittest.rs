// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/fuzzer-steps-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrFuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest, UniquePtrFuzzerStepsTestFuzzerStepsPrefixedOpcodeTest,
    allocator, make_unique,
};
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::src::base::logging::check_eq_4;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::wasm::wasm_constants::WASM_PAGE_SIZE;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::{EXPR_DROP, EXPR_I32_CONST, EXPR_MEMORY_COPY, EXPR_MEMORY_GROW, NUMERIC_PREFIX};
use crate::test_::common::wasm::wasm_run_utils::test_execution_tier;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner0};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest, base: WasmExecutionTestBase);

impl FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = WasmRunner0::<u32>::construct(test_execution_tier::LIFTOFF_FOR_FUZZING));
        // Entry: 16. memory_copy: 1000. Constant: 1. Total: 1017.
        r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
        r.build(initializer_list::of(&[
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
        ]));
        // 1. Run which does not trap.
        r.set_max_steps(2000);
        check_eq_4!(42, r.call(), c"42 == r.Call()");
        // 2. Run which should trap.
        r.set_max_steps(500);
        r.check_call_via_js_traps();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuzzerStepsTest".p(), rt::zeroed!(allocator<i8>))).0), c"FuzzerStepsPrefixedOpcode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 14)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".p(), 14), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".p(), 14), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuzzerStepsTestFuzzerStepsPrefixedOpcodeTest>(TestFactoryImpl::<FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest>::new_fuzzer_steps_test_fuzzer_steps_prefixed_opcode_test())).0).release().cast())
    };
}

impl FuzzerStepsTestFuzzerStepsPrefixedOpcodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUZZER_STEPS_TEST_FUZZER_STEPS_PREFIXED_OPCODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: FuzzerStepsTestFuzzerStepsPrefixedOpcodeTestVtable {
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
pub struct FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest, base: WasmExecutionTestBase);

impl FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(r = WasmRunner0::<u32>::construct(test_execution_tier::LIFTOFF_FOR_FUZZING));
        // Entry: 16. memory_grow: 10000. Constant: 1. Total: 10017.
        r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
        r.build(initializer_list::of(&[
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
            EXPR_MEMORY_GROW as u8,
            0,
            EXPR_DROP as u8,
            EXPR_I32_CONST as u8,
            42 & (1u8 << 7).wrapping_sub(1),
        ]));
        // 1. Run which does not trap.
        r.set_max_steps(20000);
        check_eq_4!(42, r.call(), c"42 == r.Call()");
        // 2. Run which should trap.
        r.set_max_steps(5000);
        r.check_call_via_js_traps();
    }
}

pub static FUZZER_STEPS_TEST_FUZZER_STEPS_NON_PREFIXED_OPCODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_fuzzer_steps_test_fuzzer_steps_non_prefixed_opcode_test_test_info() {
    *FUZZER_STEPS_TEST_FUZZER_STEPS_NON_PREFIXED_OPCODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuzzerStepsTest".p(), rt::zeroed!(allocator<i8>))).0), c"FuzzerStepsNonPrefixedOpcode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 31)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".p(), 31), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/fuzzer-steps-unittest.cc".p(), 31), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest>(TestFactoryImpl::<FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest>::new_fuzzer_steps_test_fuzzer_steps_non_prefixed_opcode_test())).0).release().cast())
    };
}

impl FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUZZER_STEPS_TEST_FUZZER_STEPS_NON_PREFIXED_OPCODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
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
    type_info: ptr::null(),
    slots: FuzzerStepsTestFuzzerStepsNonPrefixedOpcodeTestVtable {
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
