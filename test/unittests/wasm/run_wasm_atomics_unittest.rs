// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-atomics-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest,
    UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest,
    UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest, allocator, make_unique,
};
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::src::base::logging::{check_eq, check_eq_4, v8_fatal};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, element_size_log2_of};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::wasm_constants::WASM_PAGE_SIZE;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::{
    ATOMIC_PREFIX, EXPR_ATOMIC_FENCE, EXPR_DROP, EXPR_I32_AND, EXPR_I32_ATOMIC_ADD, EXPR_I32_ATOMIC_ADD16_U,
    EXPR_I32_ATOMIC_ADD8_U, EXPR_I32_ATOMIC_AND, EXPR_I32_ATOMIC_AND16_U, EXPR_I32_ATOMIC_AND8_U,
    EXPR_I32_ATOMIC_COMPARE_EXCHANGE, EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U, EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U,
    EXPR_I32_ATOMIC_EXCHANGE, EXPR_I32_ATOMIC_EXCHANGE16_U, EXPR_I32_ATOMIC_EXCHANGE8_U, EXPR_I32_ATOMIC_LOAD,
    EXPR_I32_ATOMIC_LOAD16_U, EXPR_I32_ATOMIC_LOAD8_U, EXPR_I32_ATOMIC_OR, EXPR_I32_ATOMIC_OR16_U,
    EXPR_I32_ATOMIC_OR8_U, EXPR_I32_ATOMIC_STORE, EXPR_I32_ATOMIC_STORE16_U, EXPR_I32_ATOMIC_STORE8_U,
    EXPR_I32_ATOMIC_SUB, EXPR_I32_ATOMIC_SUB16_U, EXPR_I32_ATOMIC_SUB8_U, EXPR_I32_ATOMIC_XOR, EXPR_I32_ATOMIC_XOR16_U,
    EXPR_I32_ATOMIC_XOR8_U, EXPR_I32_CONST, EXPR_I32_EQZ, EXPR_I64_ATOMIC_ADD, EXPR_I64_ATOMIC_AND,
    EXPR_I64_ATOMIC_COMPARE_EXCHANGE, EXPR_I64_ATOMIC_EXCHANGE, EXPR_I64_ATOMIC_LOAD, EXPR_I64_ATOMIC_OR,
    EXPR_I64_ATOMIC_STORE, EXPR_I64_ATOMIC_SUB, EXPR_I64_ATOMIC_XOR, EXPR_I64_CONST, EXPR_I64_EQZ, EXPR_LOCAL_GET,
    WasmOpcode,
};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::common::wasm::wasm_macro_gen::load_store_opcode_of;
use crate::test_::common::wasm::wasm_run_utils::{TestExecutionTier, check_trap64_2, check_trap_2, test_execution_tier};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_atomics_utils::{
    add_u16, add_u32, add_u8, add_usize, and_u16, and_u32, and_u8, and_usize, compare_exchange_u16,
    compare_exchange_u32, compare_exchange_u8, exchange_u16, exchange_u32, exchange_u8, exchange_usize, or_u16, or_u32,
    or_u8, or_usize, sub_u16, sub_u32, sub_u8, sub_usize, xor_u16, xor_u32, xor_u8, xor_usize,
};
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner, WasmRunner0, WasmRunner2};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn run_u32_bin_op(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u32, u32) -> u32>,
) {
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let memory = r.builder().add_memory_elems::<u32>((WASM_PAGE_SIZE / size_of::<u32>()) as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        0,
        ATOMIC_PREFIX as u8,
        wasm_op as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
    ]));
    let range = ValueHelper::uint32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint32_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            r.builder().write_memory(memory.add(0), initial);
            check_eq!(initial, r.call(j), c"initial == r.Call(j)");
            let expected: u32 = rt::known(expected_op)(i, j);
            check_eq!(
                expected,
                r.builder().read_memory(memory.add(0)),
                c"expected == r.builder().ReadMemory(&memory[0])"
            );
        }
    }
}

pub unsafe fn run_u32_bin_op_const(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u32, u32) -> u32>,
) {
    let range = ValueHelper::uint32_vector();
    for i in rt::values(range.begin(), range.end()) {
        rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
        let memory = r.builder().add_memory_elems::<u32>((WASM_PAGE_SIZE / size_of::<u32>()) as u32, AddressType::I32);
        r.build(initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            ((i & (1u32 << 7).wrapping_sub(1)) | 0x80) as u8,
            (((i as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((i as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((i as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((i as i32 >> 28) & ((1 << 7) - 1)) as u8,
            ATOMIC_PREFIX as u8,
            wasm_op as u8,
            element_size_log2_of(MachineRepresentation::Word32) as u8,
            0,
        ]));
        let range_2 = ValueHelper::uint32_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let initial = j;
            r.builder().write_memory(memory.add(0), initial);
            check_eq!(initial, r.call(), c"initial == r.Call()");
            let expected: u32 = rt::known(expected_op)(j, i);
            check_eq!(
                expected,
                r.builder().read_memory(memory.add(0)),
                c"expected == r.builder().ReadMemory(&memory[0])"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_add(test_execution_tier::LIFTOFF); }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_and(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicAnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_and_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_exchange(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicExchange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_exchange_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_or(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicOr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_or_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_sub(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicSub".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_sub_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_xor(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicXor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_xor_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_add(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_add_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_and(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicAnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_and_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_exchange(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicExchange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_exchange_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_or(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicOr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_or_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_sub(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicSub".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_sub_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_xor(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicXor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 62)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 62), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_xor_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_add(execution_tier: TestExecutionTier) {
    run_u32_bin_op(execution_tier, EXPR_I32_ATOMIC_ADD, Some(add_u32));
    run_u32_bin_op_const(execution_tier, EXPR_I32_ATOMIC_ADD, Some(add_u32));
}

pub unsafe fn run_wasm_i32_atomic_and(execution_tier: TestExecutionTier) {
    run_u32_bin_op(execution_tier, EXPR_I32_ATOMIC_AND, Some(and_u32));
    run_u32_bin_op_const(execution_tier, EXPR_I32_ATOMIC_AND, Some(and_u32));
}

pub unsafe fn run_wasm_i32_atomic_exchange(execution_tier: TestExecutionTier) {
    run_u32_bin_op(execution_tier, EXPR_I32_ATOMIC_EXCHANGE, Some(exchange_u32));
    run_u32_bin_op_const(execution_tier, EXPR_I32_ATOMIC_EXCHANGE, Some(exchange_u32));
}

pub unsafe fn run_wasm_i32_atomic_or(execution_tier: TestExecutionTier) {
    run_u32_bin_op(execution_tier, EXPR_I32_ATOMIC_OR, Some(or_u32));
    run_u32_bin_op_const(execution_tier, EXPR_I32_ATOMIC_OR, Some(or_u32));
}

pub unsafe fn run_wasm_i32_atomic_sub(execution_tier: TestExecutionTier) {
    run_u32_bin_op(execution_tier, EXPR_I32_ATOMIC_SUB, Some(sub_u32));
    run_u32_bin_op_const(execution_tier, EXPR_I32_ATOMIC_SUB, Some(sub_u32));
}

pub unsafe fn run_wasm_i32_atomic_xor(execution_tier: TestExecutionTier) {
    run_u32_bin_op(execution_tier, EXPR_I32_ATOMIC_XOR, Some(xor_u32));
    run_u32_bin_op_const(execution_tier, EXPR_I32_ATOMIC_XOR, Some(xor_u32));
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTestVtable {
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

pub unsafe fn run_u16_bin_op(
    tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u16, u16) -> u16>,
) {
    rt::object!(r = WasmRunner::<u32, u32>::construct(tier));
    let memory = r.builder().add_memory_elems::<u16>((WASM_PAGE_SIZE / size_of::<u16>()) as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        0,
        ATOMIC_PREFIX as u8,
        wasm_op as u8,
        element_size_log2_of(MachineRepresentation::Word16) as u8,
        0,
    ]));
    let range = ValueHelper::uint16_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint16_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            r.builder().write_memory(memory.add(0), initial);
            let _cmp = initial as u32 == r.call(j as u32);
            rt::check!(_cmp, v8_fatal, c"initial == r.Call(j)");
            let expected: u16 = rt::known(expected_op)(i, j);
            check_eq!(
                expected,
                r.builder().read_memory(memory.add(0)),
                c"expected == r.builder().ReadMemory(&memory[0])"
            );
        }
    }
}

pub unsafe fn run_u16_bin_op_const(
    tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u16, u16) -> u16>,
) {
    let range = ValueHelper::uint16_vector();
    for i in rt::values(range.begin(), range.end()) {
        rt::object!(r = WasmRunner0::<u32>::construct(tier));
        let memory = r.builder().add_memory_elems::<u16>((WASM_PAGE_SIZE / size_of::<u16>()) as u32, AddressType::I32);
        r.build(initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            (i as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((i as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((i as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((i as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((i as i32 >> 28) & ((1 << 7) - 1)) as u8,
            ATOMIC_PREFIX as u8,
            wasm_op as u8,
            element_size_log2_of(MachineRepresentation::Word16) as u8,
            0,
        ]));
        let range_2 = ValueHelper::uint16_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let initial = j;
            r.builder().write_memory(memory.add(0), initial);
            let _cmp = initial as u32 == r.call();
            rt::check!(_cmp, v8_fatal, c"initial == r.Call()");
            let expected: u16 = rt::known(expected_op)(j, i);
            check_eq!(
                expected,
                r.builder().read_memory(memory.add(0)),
                c"expected == r.builder().ReadMemory(&memory[0])"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_add16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_add16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicAdd16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_add16_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_and16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_and16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicAnd16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_and16_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_exchange16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_exchange16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicExchange16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_exchange16_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_or16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_or16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicOr16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_or16_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_sub16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_sub16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicSub16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_sub16_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_xor16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_xor16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicXor16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_xor16_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_add16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_add16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicAdd16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_add16_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_and16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_and16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicAnd16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_and16_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_exchange16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_exchange16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicExchange16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_exchange16_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_or16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_or16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicOr16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_or16_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_sub16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_sub16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicSub16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_sub16_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_xor16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_xor16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicXor16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_xor16_u_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_add16_u(execution_tier: TestExecutionTier) {
    run_u16_bin_op(execution_tier, EXPR_I32_ATOMIC_ADD16_U, Some(add_u16));
    run_u16_bin_op_const(execution_tier, EXPR_I32_ATOMIC_ADD16_U, Some(add_u16));
}

pub unsafe fn run_wasm_i32_atomic_and16_u(execution_tier: TestExecutionTier) {
    run_u16_bin_op(execution_tier, EXPR_I32_ATOMIC_AND16_U, Some(and_u16));
    run_u16_bin_op_const(execution_tier, EXPR_I32_ATOMIC_AND16_U, Some(and_u16));
}

pub unsafe fn run_wasm_i32_atomic_exchange16_u(execution_tier: TestExecutionTier) {
    run_u16_bin_op(execution_tier, EXPR_I32_ATOMIC_EXCHANGE16_U, Some(exchange_u16));
    run_u16_bin_op_const(execution_tier, EXPR_I32_ATOMIC_EXCHANGE16_U, Some(exchange_u16));
}

pub unsafe fn run_wasm_i32_atomic_or16_u(execution_tier: TestExecutionTier) {
    run_u16_bin_op(execution_tier, EXPR_I32_ATOMIC_OR16_U, Some(or_u16));
    run_u16_bin_op_const(execution_tier, EXPR_I32_ATOMIC_OR16_U, Some(or_u16));
}

pub unsafe fn run_wasm_i32_atomic_sub16_u(execution_tier: TestExecutionTier) {
    run_u16_bin_op(execution_tier, EXPR_I32_ATOMIC_SUB16_U, Some(sub_u16));
    run_u16_bin_op_const(execution_tier, EXPR_I32_ATOMIC_SUB16_U, Some(sub_u16));
}

pub unsafe fn run_wasm_i32_atomic_xor16_u(execution_tier: TestExecutionTier) {
    run_u16_bin_op(execution_tier, EXPR_I32_ATOMIC_XOR16_U, Some(xor_u16));
    run_u16_bin_op_const(execution_tier, EXPR_I32_ATOMIC_XOR16_U, Some(xor_u16));
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTestVtable {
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

pub unsafe fn run_u8_bin_op(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u8, u8) -> u8>,
) {
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let memory = r.builder().add_memory_elems::<u8>(WASM_PAGE_SIZE as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        0,
        ATOMIC_PREFIX as u8,
        wasm_op as u8,
        element_size_log2_of(MachineRepresentation::Word8) as u8,
        0,
    ]));
    let range = ValueHelper::uint8_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint8_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            r.builder().write_memory(memory.add(0), initial);
            let _cmp = initial as u32 == r.call(j as u32);
            rt::check!(_cmp, v8_fatal, c"initial == r.Call(j)");
            let expected: u8 = rt::known(expected_op)(i, j);
            check_eq!(
                expected,
                r.builder().read_memory(memory.add(0)),
                c"expected == r.builder().ReadMemory(&memory[0])"
            );
        }
    }
}

pub unsafe fn run_u8_bin_op_const(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u8, u8) -> u8>,
) {
    let range = ValueHelper::uint8_vector();
    for i in rt::values(range.begin(), range.end()) {
        rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
        let memory = r.builder().add_memory_elems::<u8>(WASM_PAGE_SIZE as u32, AddressType::I32);
        r.build(initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_CONST as u8,
            (i & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((i as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((i as i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((i as i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((i as i32 >> 28) & ((1 << 7) - 1)) as u8,
            ATOMIC_PREFIX as u8,
            wasm_op as u8,
            element_size_log2_of(MachineRepresentation::Word8) as u8,
            0,
        ]));
        let range_2 = ValueHelper::uint8_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let initial = j;
            r.builder().write_memory(memory.add(0), initial);
            let _cmp = initial as u32 == r.call();
            rt::check!(_cmp, v8_fatal, c"initial == r.Call()");
            let expected: u8 = rt::known(expected_op)(j, i);
            check_eq!(
                expected,
                r.builder().read_memory(memory.add(0)),
                c"expected == r.builder().ReadMemory(&memory[0])"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_add8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_add8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicAdd8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_add8_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_and8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_and8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicAnd8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_and8_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_exchange8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_exchange8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicExchange8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_exchange8_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_or8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_or8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicOr8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_or8_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_sub8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_sub8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicSub8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_sub8_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_xor8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_xor8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicXor8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_xor8_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_add8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_add8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicAdd8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_add8_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_and8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_and8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicAnd8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_and8_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_exchange8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_exchange8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicExchange8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_exchange8_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_or8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_or8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicOr8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_or8_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_sub8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_sub8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicSub8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_sub8_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_xor8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_xor8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicXor8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_xor8_u_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_add8_u(execution_tier: TestExecutionTier) {
    run_u8_bin_op(execution_tier, EXPR_I32_ATOMIC_ADD8_U, Some(add_u8));
    run_u8_bin_op_const(execution_tier, EXPR_I32_ATOMIC_ADD8_U, Some(add_u8));
}

pub unsafe fn run_wasm_i32_atomic_and8_u(execution_tier: TestExecutionTier) {
    run_u8_bin_op(execution_tier, EXPR_I32_ATOMIC_AND8_U, Some(and_u8));
    run_u8_bin_op_const(execution_tier, EXPR_I32_ATOMIC_AND8_U, Some(and_u8));
}

pub unsafe fn run_wasm_i32_atomic_exchange8_u(execution_tier: TestExecutionTier) {
    run_u8_bin_op(execution_tier, EXPR_I32_ATOMIC_EXCHANGE8_U, Some(exchange_u8));
    run_u8_bin_op_const(execution_tier, EXPR_I32_ATOMIC_EXCHANGE8_U, Some(exchange_u8));
}

pub unsafe fn run_wasm_i32_atomic_or8_u(execution_tier: TestExecutionTier) {
    run_u8_bin_op(execution_tier, EXPR_I32_ATOMIC_OR8_U, Some(or_u8));
    run_u8_bin_op_const(execution_tier, EXPR_I32_ATOMIC_OR8_U, Some(or_u8));
}

pub unsafe fn run_wasm_i32_atomic_sub8_u(execution_tier: TestExecutionTier) {
    run_u8_bin_op(execution_tier, EXPR_I32_ATOMIC_SUB8_U, Some(sub_u8));
    run_u8_bin_op_const(execution_tier, EXPR_I32_ATOMIC_SUB8_U, Some(sub_u8));
}

pub unsafe fn run_wasm_i32_atomic_xor8_u(execution_tier: TestExecutionTier) {
    run_u8_bin_op(execution_tier, EXPR_I32_ATOMIC_XOR8_U, Some(xor_u8));
    run_u8_bin_op_const(execution_tier, EXPR_I32_ATOMIC_XOR8_U, Some(xor_u8));
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTestVtable {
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

pub unsafe fn run_u64_bin_op(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(usize, usize) -> usize>,
) {
    rt::object!(r = WasmRunner::<usize, usize>::construct(execution_tier));
    let memory = r.builder().add_memory_elems::<usize>((WASM_PAGE_SIZE / size_of::<usize>()) as u32, AddressType::I32);
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        0,
        ATOMIC_PREFIX as u8,
        wasm_op as u8,
        element_size_log2_of(MachineRepresentation::Word64) as u8,
        0,
    ]));
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            r.builder().write_memory(memory.add(0), initial);
            check_eq!(initial, r.call(j), c"initial == r.Call(j)");
            let expected: usize = rt::known(expected_op)(i, j);
            check_eq!(
                expected,
                r.builder().read_memory(memory.add(0)),
                c"expected == r.builder().ReadMemory(&memory[0])"
            );
        }
    }
}

pub unsafe fn run_u64_bin_op_const(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(usize, usize) -> usize>,
) {
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        rt::object!(r = WasmRunner0::<usize>::construct(execution_tier));
        let memory =
            r.builder().add_memory_elems::<usize>((WASM_PAGE_SIZE / size_of::<usize>()) as u32, AddressType::I32);
        r.build(initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I64_CONST as u8,
            ((i & ((1i32 << 7) - 1) as usize) | 0x80) as u8,
            (((i as isize >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((i as isize >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((i as isize >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((i as isize >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((i as isize >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((i as isize >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((i as isize >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((i as isize >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            ((i as isize >> 63) & ((1i32 << 7) - 1) as isize) as u8,
            ATOMIC_PREFIX as u8,
            wasm_op as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
        ]));
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let initial = j;
            r.builder().write_memory(memory.add(0), initial);
            check_eq!(initial, r.call(), c"initial == r.Call()");
            let expected: usize = rt::known(expected_op)(j, i);
            check_eq!(
                expected,
                r.builder().read_memory(memory.add(0)),
                c"expected == r.builder().ReadMemory(&memory[0])"
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_add(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_add_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I64AtomicAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 206)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_and(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I64AtomicAnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 206)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_and_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_exchange(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I64AtomicExchange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 206)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_exchange_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_or(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I64AtomicOr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 206)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_or_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_sub(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I64AtomicSub".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 206)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_sub_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_xor(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I64AtomicXor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 206)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_xor_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_add(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_add_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I64AtomicAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 206)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_and(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I64AtomicAnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 206)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_and_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_exchange(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I64AtomicExchange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 206)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_exchange_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_or(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I64AtomicOr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 206)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_or_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_sub(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I64AtomicSub".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 206)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_sub_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_xor(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I64AtomicXor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 206)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 206), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_xor_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i64_atomic_add(execution_tier: TestExecutionTier) {
    run_u64_bin_op(execution_tier, EXPR_I64_ATOMIC_ADD, Some(add_usize));
    run_u64_bin_op_const(execution_tier, EXPR_I64_ATOMIC_ADD, Some(add_usize));
}

pub unsafe fn run_wasm_i64_atomic_and(execution_tier: TestExecutionTier) {
    run_u64_bin_op(execution_tier, EXPR_I64_ATOMIC_AND, Some(and_usize));
    run_u64_bin_op_const(execution_tier, EXPR_I64_ATOMIC_AND, Some(and_usize));
}

pub unsafe fn run_wasm_i64_atomic_exchange(execution_tier: TestExecutionTier) {
    run_u64_bin_op(execution_tier, EXPR_I64_ATOMIC_EXCHANGE, Some(exchange_usize));
    run_u64_bin_op_const(execution_tier, EXPR_I64_ATOMIC_EXCHANGE, Some(exchange_usize));
}

pub unsafe fn run_wasm_i64_atomic_or(execution_tier: TestExecutionTier) {
    run_u64_bin_op(execution_tier, EXPR_I64_ATOMIC_OR, Some(or_usize));
    run_u64_bin_op_const(execution_tier, EXPR_I64_ATOMIC_OR, Some(or_usize));
}

pub unsafe fn run_wasm_i64_atomic_sub(execution_tier: TestExecutionTier) {
    run_u64_bin_op(execution_tier, EXPR_I64_ATOMIC_SUB, Some(sub_usize));
    run_u64_bin_op_const(execution_tier, EXPR_I64_ATOMIC_SUB, Some(sub_usize));
}

pub unsafe fn run_wasm_i64_atomic_xor(execution_tier: TestExecutionTier) {
    run_u64_bin_op(execution_tier, EXPR_I64_ATOMIC_XOR, Some(xor_usize));
    run_u64_bin_op_const(execution_tier, EXPR_I64_ATOMIC_XOR, Some(xor_usize));
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_compare_exchange(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicCompareExchange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 209)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 209), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 209), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_compare_exchange(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicCompareExchange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 209)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 209), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 209), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_compare_exchange(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<u32, u32, u32>::construct(execution_tier));
    let memory = r.builder().add_memory_elems::<u32>((WASM_PAGE_SIZE / size_of::<u32>()) as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_COMPARE_EXCHANGE as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
    ]));
    let range = ValueHelper::uint32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint32_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            r.builder().write_memory(memory.add(0), initial);
            check_eq!(initial, r.call(i, j), c"initial == r.Call(i, j)");
            let expected = compare_exchange_u32(initial, i, j);
            check_eq!(
                expected,
                r.builder().read_memory(memory.add(0)),
                c"expected == r.builder().ReadMemory(&memory[0])"
            );
        }
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_compare_exchange16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE16_U_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicCompareExchange16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 229)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 229), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 229), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange16_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_compare_exchange16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE16_U_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicCompareExchange16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 229)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 229), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 229), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange16_u_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_compare_exchange16_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<u32, u32, u32>::construct(execution_tier));
    let memory = r.builder().add_memory_elems::<u16>((WASM_PAGE_SIZE / size_of::<u16>()) as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U as u8,
        element_size_log2_of(MachineRepresentation::Word16) as u8,
        0,
    ]));
    let range = ValueHelper::uint16_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint16_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            r.builder().write_memory(memory.add(0), initial);
            let _cmp = initial as u32 == r.call(i as u32, j as u32);
            rt::check!(_cmp, v8_fatal, c"initial == r.Call(i, j)");
            let expected = compare_exchange_u16(initial, i, j);
            check_eq!(
                expected,
                r.builder().read_memory(memory.add(0)),
                c"expected == r.builder().ReadMemory(&memory[0])"
            );
        }
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_compare_exchange8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE8_U_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicCompareExchange8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 249)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 249), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 249), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange8_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_compare_exchange8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE8_U_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicCompareExchange8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 249)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 249), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 249), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange8_u_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_compare_exchange8_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<u32, u32, u32>::construct(execution_tier));
    let memory = r.builder().add_memory_elems::<u8>(WASM_PAGE_SIZE as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U as u8,
        element_size_log2_of(MachineRepresentation::Word8) as u8,
        0,
    ]));
    let range = ValueHelper::uint8_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint8_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            r.builder().write_memory(memory.add(0), initial);
            let _cmp = initial as u32 == r.call(i as u32, j as u32);
            rt::check!(_cmp, v8_fatal, c"initial == r.Call(i, j)");
            let expected = compare_exchange_u8(initial, i, j);
            check_eq!(
                expected,
                r.builder().read_memory(memory.add(0)),
                c"expected == r.builder().ReadMemory(&memory[0])"
            );
        }
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_compare_exchange_fail(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange_fail_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicCompareExchange_fail".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 268)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 268), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 268), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange_fail_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_compare_exchange_fail(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange_fail_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicCompareExchange_fail".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 268)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 268), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 268), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange_fail_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_compare_exchange_fail(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<u32, u32, u32>::construct(execution_tier));
    let memory = r.builder().add_memory_elems::<u32>((WASM_PAGE_SIZE / size_of::<u32>()) as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_COMPARE_EXCHANGE as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
    ]));
    // The original value at the memory location.
    let old_val: u32 = 4;
    // The value we use as the expected value for the compare-exchange so that it
    // fails.
    let expected: u32 = 6;
    // The new value for the compare-exchange.
    let new_val: u32 = 5;
    r.builder().write_memory(memory.add(0), old_val);
    check_eq!(old_val, r.call(expected, new_val), c"old_val == r.Call(expected, new_val)");
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_load(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicLoad".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 289)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 289), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 289), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_load(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicLoad".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 289)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 289), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 289), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_load(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    let memory = r.builder().add_memory_elems::<u32>((WASM_PAGE_SIZE / size_of::<u32>()) as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_LOAD as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
    ]));
    let range = ValueHelper::uint32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        r.builder().write_memory(memory.add(0), expected);
        check_eq!(expected, r.call(), c"expected == r.Call()");
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_load16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicLoad16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 304)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 304), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 304), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load16_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_load16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicLoad16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 304)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 304), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 304), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load16_u_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_load16_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    let memory = r.builder().add_memory_elems::<u16>((WASM_PAGE_SIZE / size_of::<u16>()) as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_LOAD16_U as u8,
        element_size_log2_of(MachineRepresentation::Word16) as u8,
        0,
    ]));
    let range = ValueHelper::uint16_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        r.builder().write_memory(memory.add(0), expected);
        let _cmp = expected as u32 == r.call();
        rt::check!(_cmp, v8_fatal, c"expected == r.Call()");
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_load8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicLoad8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 319)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 319), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 319), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load8_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_load8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicLoad8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 319)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 319), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 319), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load8_u_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_load8_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    let memory = r.builder().add_memory_elems::<u8>(WASM_PAGE_SIZE as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_LOAD8_U as u8,
        element_size_log2_of(MachineRepresentation::Word8) as u8,
        0,
    ]));
    let range = ValueHelper::uint8_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        r.builder().write_memory(memory.add(0), expected);
        let _cmp = expected as u32 == r.call();
        rt::check!(_cmp, v8_fatal, c"expected == r.Call()");
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_store_load(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_load_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicStoreLoad".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 333)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 333), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 333), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_load_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_store_load(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_load_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicStoreLoad".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 333)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 333), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 333), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_load_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_store_load(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let memory = r.builder().add_memory_elems::<u32>((WASM_PAGE_SIZE / size_of::<u32>()) as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        0,
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_STORE as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_LOAD as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
    ]));
    let range = ValueHelper::uint32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        check_eq!(expected, r.call(i), c"expected == r.Call(i)");
        check_eq!(expected, r.builder().read_memory(memory.add(0)), c"expected == r.builder().ReadMemory(&memory[0])");
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_store_load16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_load16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicStoreLoad16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 352)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 352), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 352), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_load16_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_store_load16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_load16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicStoreLoad16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 352)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 352), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 352), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_load16_u_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_store_load16_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let memory = r.builder().add_memory_elems::<u16>((WASM_PAGE_SIZE / size_of::<u16>()) as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        0,
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_STORE16_U as u8,
        element_size_log2_of(MachineRepresentation::Word16) as u8,
        0,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_LOAD16_U as u8,
        element_size_log2_of(MachineRepresentation::Word16) as u8,
        0,
    ]));
    let range = ValueHelper::uint16_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        let _cmp = expected as u32 == r.call(i as u32);
        rt::check!(_cmp, v8_fatal, c"expected == r.Call(i)");
        check_eq!(expected, r.builder().read_memory(memory.add(0)), c"expected == r.builder().ReadMemory(&memory[0])");
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_store_load8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_load8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicStoreLoad8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 371)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 371), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 371), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_load8_u_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_store_load8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_load8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicStoreLoad8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 371)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 371), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 371), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_load8_u_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_store_load8_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let memory = r.builder().add_memory_elems::<u8>(WASM_PAGE_SIZE as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        0,
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_STORE8_U as u8,
        element_size_log2_of(MachineRepresentation::Word8) as u8,
        0,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_LOAD8_U as u8,
        element_size_log2_of(MachineRepresentation::Word8) as u8,
        0,
    ]));
    let range = ValueHelper::uint8_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        let _cmp = expected as u32 == r.call(i as u32);
        rt::check!(_cmp, v8_fatal, c"expected == r.Call(i)");
        check_eq!(i, r.builder().read_memory(memory.add(0)), c"i == r.builder().ReadMemory(&memory[0])");
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_store_parameter(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_PARAMETER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_parameter_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_PARAMETER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicStoreParameter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 389)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 389), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 389), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_parameter_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_store_parameter(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_PARAMETER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_parameter_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_PARAMETER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicStoreParameter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 389)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 389), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 389), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_parameter_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_store_parameter(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let memory = r.builder().add_memory_elems::<u32>((WASM_PAGE_SIZE / size_of::<u32>()) as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        0,
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_STORE as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_LOCAL_GET as u8,
        0,
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_ADD as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
    ]));
    check_eq_4!(10, r.call(10), c"10 == r.Call(10)");
    check_eq_4!(20, r.builder().read_memory(memory.add(0)), c"20 == r.builder().ReadMemory(&memory[0])");
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_PARAMETER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_PARAMETER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_PARAMETER_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_PARAMETER_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest {
    pub unsafe fn test_body(&self) { run_wasm_atomic_fence(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_FENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_atomic_fence_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_FENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_AtomicFence".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 404)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 404), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 404), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest>::new_run_wasm_atomics_test_run_wasm_liftoff_atomic_fence_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest {
    pub unsafe fn test_body(&self) { run_wasm_atomic_fence(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_FENCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_atomic_fence_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_FENCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_AtomicFence".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 404)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 404), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 404), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest>::new_run_wasm_atomics_test_run_wasm_turbofan_atomic_fence_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_atomic_fence(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    // Note that this test specifically doesn't use a shared memory, as the fence
    // instruction does not target a particular linear memory. It may occur in
    // modules which declare no memory, or a non-shared memory, without causing a
    // validation error.

    r.build(initializer_list::of(&[
        ATOMIC_PREFIX as u8,
        EXPR_ATOMIC_FENCE as u8,
        0,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
    ]));
    check_eq_4!(0, r.call(), c"0 == r.Call()");
}

impl RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_FENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_FENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_FENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_FENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest {
    pub unsafe fn test_body(&self) { run_wasm_atomic_store_no_considered_effectful(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_atomic_store_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_AtomicStoreNoConsideredEffectful".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 415)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 415), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 415), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest>::new_run_wasm_atomics_test_run_wasm_liftoff_atomic_store_no_considered_effectful_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest {
    pub unsafe fn test_body(&self) { run_wasm_atomic_store_no_considered_effectful(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_atomic_store_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_AtomicStoreNoConsideredEffectful".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 415)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 415), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 415), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest>::new_run_wasm_atomics_test_run_wasm_turbofan_atomic_store_no_considered_effectful_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_atomic_store_no_considered_effectful(execution_tier: TestExecutionTier) {
    // Use {Load} instead of {trapping_load}.
    rt::object!(
        scope_wasm_enforce_bounds_checks =
            FlagScope::<bool>::construct(V8_FLAGS.p().wasm_enforce_bounds_checks.p(), true)
    );
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    r.builder().add_memory_elems::<i32>((WASM_PAGE_SIZE / size_of::<i32>()) as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        load_store_opcode_of(MachineType::Int64(), false) as u8,
        0,
        0,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_CONST as u8,
        20 & (1u8 << 7).wrapping_sub(1),
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_STORE as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
        EXPR_I64_EQZ as u8,
    ]));
    check_eq_4!(1, r.call(), c"1 == r.Call()");
}

impl RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTestVtable {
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

pub unsafe fn run_no_effect_test(execution_tier: TestExecutionTier, wasm_op: WasmOpcode) {
    // Use {Load} instead of {trapping_load}.
    rt::object!(
        scope_wasm_enforce_bounds_checks =
            FlagScope::<bool>::construct(V8_FLAGS.p().wasm_enforce_bounds_checks.p(), true)
    );
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    r.builder().add_memory_elems::<i32>((WASM_PAGE_SIZE / size_of::<i32>()) as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        load_store_opcode_of(MachineType::Int64(), false) as u8,
        0,
        0,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_CONST as u8,
        20 & (1u8 << 7).wrapping_sub(1),
        ATOMIC_PREFIX as u8,
        wasm_op as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
        EXPR_DROP as u8,
        EXPR_I64_EQZ as u8,
    ]));
    check_eq_4!(1, r.call(), c"1 == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest {
    pub unsafe fn test_body(&self) { run_wasm_atomic_add_no_considered_effectful(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_atomic_add_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_AtomicAddNoConsideredEffectful".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 442)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 442), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 442), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest>::new_run_wasm_atomics_test_run_wasm_liftoff_atomic_add_no_considered_effectful_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest {
    pub unsafe fn test_body(&self) { run_wasm_atomic_add_no_considered_effectful(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_atomic_add_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_AtomicAddNoConsideredEffectful".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 442)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 442), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 442), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest>::new_run_wasm_atomics_test_run_wasm_turbofan_atomic_add_no_considered_effectful_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_atomic_add_no_considered_effectful(execution_tier: TestExecutionTier) {
    run_no_effect_test(execution_tier, EXPR_I32_ATOMIC_ADD);
}

impl RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest {
    pub unsafe fn test_body(&self) { run_wasm_atomic_exchange_no_considered_effectful(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_atomic_exchange_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_AtomicExchangeNoConsideredEffectful".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 446)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 446), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 446), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest>::new_run_wasm_atomics_test_run_wasm_liftoff_atomic_exchange_no_considered_effectful_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest {
    pub unsafe fn test_body(&self) { run_wasm_atomic_exchange_no_considered_effectful(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_atomic_exchange_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_AtomicExchangeNoConsideredEffectful".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 446)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 446), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 446), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest>::new_run_wasm_atomics_test_run_wasm_turbofan_atomic_exchange_no_considered_effectful_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_atomic_exchange_no_considered_effectful(execution_tier: TestExecutionTier) {
    run_no_effect_test(execution_tier, EXPR_I32_ATOMIC_EXCHANGE);
}

impl RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest {
    pub unsafe fn test_body(&self) {
        run_wasm_atomic_compare_exchange_no_considered_effectful(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_atomic_compare_exchange_no_considered_effectful_test_test_info()
 {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 450)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 450), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 450), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest>::new_run_wasm_atomics_test_run_wasm_liftoff_atomic_compare_exchange_no_considered_effectful_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest {
    pub unsafe fn test_body(&self) {
        run_wasm_atomic_compare_exchange_no_considered_effectful(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_atomic_compare_exchange_no_considered_effectful_test_test_info()
 {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 450)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 450), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 450), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest>::new_run_wasm_atomics_test_run_wasm_turbofan_atomic_compare_exchange_no_considered_effectful_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_atomic_compare_exchange_no_considered_effectful(execution_tier: TestExecutionTier) {
    // Use {Load} instead of {trapping_load}.
    rt::object!(
        scope_wasm_enforce_bounds_checks =
            FlagScope::<bool>::construct(V8_FLAGS.p().wasm_enforce_bounds_checks.p(), true)
    );
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    r.builder().add_memory_elems::<i32>((WASM_PAGE_SIZE / size_of::<i32>()) as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        load_store_opcode_of(MachineType::Int32(), false) as u8,
        0,
        0,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_CONST as u8,
        30 & (1u8 << 7).wrapping_sub(1),
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_COMPARE_EXCHANGE as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
        EXPR_DROP as u8,
        EXPR_I32_EQZ as u8,
    ]));
    check_eq_4!(1, r.call(), c"1 == r.Call()");
}

impl RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_load_trap(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_TRAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_TRAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicLoad_trap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 464)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 464), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 464), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load_trap_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_load_trap(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_TRAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_TRAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicLoad_trap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 464)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 464), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 464), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load_trap_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_load_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        (WASM_PAGE_SIZE as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        (((WASM_PAGE_SIZE as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        ((WASM_PAGE_SIZE as i32 >> 14) & ((1 << 7) - 1)) as u8,
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_LOAD as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
    ]));
    check_trap_2!(Ptr::to(&mut r.call()), c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call())) & 0xFFFFFFFF");
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_TRAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_TRAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_load_trap(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_TRAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_load_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_TRAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I64AtomicLoad_trap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 473)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 473), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 473), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_load_trap_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_load_trap(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_TRAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_load_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_TRAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I64AtomicLoad_trap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 473)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 473), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 473), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_load_trap_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i64_atomic_load_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<usize>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        (WASM_PAGE_SIZE as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        (((WASM_PAGE_SIZE as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        ((WASM_PAGE_SIZE as i32 >> 14) & ((1 << 7) - 1)) as u8,
        ATOMIC_PREFIX as u8,
        EXPR_I64_ATOMIC_LOAD as u8,
        element_size_log2_of(MachineRepresentation::Word64) as u8,
        0,
    ]));
    check_trap64_2!(
        Ptr::to(&mut r.call()),
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call())) & 0xFFFFFFFFFFFFFFFF"
    );
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_TRAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_TRAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_store_trap(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_TRAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_TRAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicStore_trap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 482)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 482), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 482), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_trap_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_store_trap(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_TRAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_TRAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicStore_trap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 482)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 482), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 482), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_trap_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_store_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        (WASM_PAGE_SIZE as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        (((WASM_PAGE_SIZE as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        ((WASM_PAGE_SIZE as i32 >> 14) & ((1 << 7) - 1)) as u8,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_STORE as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
    ]));
    check_trap_2!(Ptr::to(&mut r.call()), c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call())) & 0xFFFFFFFF");
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_TRAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_TRAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_store_trap(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_TRAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_store_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_TRAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I64AtomicStore_trap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 493)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 493), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 493), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_store_trap_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_store_trap(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_TRAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_store_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_TRAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I64AtomicStore_trap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 493)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 493), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 493), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_store_trap_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i64_atomic_store_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        (WASM_PAGE_SIZE as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        (((WASM_PAGE_SIZE as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        ((WASM_PAGE_SIZE as i32 >> 14) & ((1 << 7) - 1)) as u8,
        EXPR_I64_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        ATOMIC_PREFIX as u8,
        EXPR_I64_ATOMIC_STORE as u8,
        element_size_log2_of(MachineRepresentation::Word64) as u8,
        0,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
    ]));
    check_trap_2!(Ptr::to(&mut r.call()), c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call())) & 0xFFFFFFFF");
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_TRAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_TRAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_load_not_opt_out(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_NOT_OPT_OUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load_not_opt_out_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_NOT_OPT_OUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicLoad_NotOptOut".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 504)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 504), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 504), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load_not_opt_out_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_load_not_opt_out(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_NOT_OPT_OUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load_not_opt_out_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_NOT_OPT_OUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicLoad_NotOptOut".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 504)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 504), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 504), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load_not_opt_out_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_load_not_opt_out(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        (WASM_PAGE_SIZE as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        (((WASM_PAGE_SIZE as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        ((WASM_PAGE_SIZE as i32 >> 14) & ((1 << 7) - 1)) as u8,
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_LOAD as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_AND as u8,
    ]));
    check_trap_2!(Ptr::to(&mut r.call()), c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call())) & 0xFFFFFFFF");
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_NOT_OPT_OUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_NOT_OPT_OUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_NOT_OPT_OUT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_NOT_OPT_OUT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTestVtable {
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

pub unsafe fn run_u32_bin_op_oob(execution_tier: TestExecutionTier, wasm_op: WasmOpcode) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        (WASM_PAGE_SIZE as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        (((WASM_PAGE_SIZE as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        ((WASM_PAGE_SIZE as i32 >> 14) & ((1 << 7) - 1)) as u8,
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        ATOMIC_PREFIX as u8,
        wasm_op as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
    ]));
    check_trap_2!(Ptr::to(&mut r.call()), c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call())) & 0xFFFFFFFF");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i32_atomic_add(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_add_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_OOB_I32AtomicAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 530)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i32_atomic_and(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_OOB_I32AtomicAnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 530)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_and_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i32_atomic_exchange(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_OOB_I32AtomicExchange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 530)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_exchange_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i32_atomic_or(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_OOB_I32AtomicOr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 530)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_or_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i32_atomic_sub(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_SUB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_OOB_I32AtomicSub".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 530)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_sub_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i32_atomic_xor(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_XOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_OOB_I32AtomicXor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 530)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_xor_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i32_atomic_add(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_add_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_OOB_I32AtomicAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 530)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i32_atomic_and(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_OOB_I32AtomicAnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 530)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_and_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i32_atomic_exchange(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_OOB_I32AtomicExchange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 530)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_exchange_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i32_atomic_or(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_OOB_I32AtomicOr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 530)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_or_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i32_atomic_sub(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_SUB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_OOB_I32AtomicSub".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 530)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_sub_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i32_atomic_xor(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_XOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_OOB_I32AtomicXor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 530)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 530), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_xor_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_oob_i32_atomic_add(execution_tier: TestExecutionTier) {
    run_u32_bin_op_oob(execution_tier, EXPR_I32_ATOMIC_ADD);
}

pub unsafe fn run_wasm_oob_i32_atomic_and(execution_tier: TestExecutionTier) {
    run_u32_bin_op_oob(execution_tier, EXPR_I32_ATOMIC_AND);
}

pub unsafe fn run_wasm_oob_i32_atomic_exchange(execution_tier: TestExecutionTier) {
    run_u32_bin_op_oob(execution_tier, EXPR_I32_ATOMIC_EXCHANGE);
}

pub unsafe fn run_wasm_oob_i32_atomic_or(execution_tier: TestExecutionTier) {
    run_u32_bin_op_oob(execution_tier, EXPR_I32_ATOMIC_OR);
}

pub unsafe fn run_wasm_oob_i32_atomic_sub(execution_tier: TestExecutionTier) {
    run_u32_bin_op_oob(execution_tier, EXPR_I32_ATOMIC_SUB);
}

pub unsafe fn run_wasm_oob_i32_atomic_xor(execution_tier: TestExecutionTier) {
    run_u32_bin_op_oob(execution_tier, EXPR_I32_ATOMIC_XOR);
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_EXCHANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_SUB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_XOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_EXCHANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_SUB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_XOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTestVtable {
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

pub unsafe fn run_u64_bin_op_oob(execution_tier: TestExecutionTier, wasm_op: WasmOpcode) {
    rt::object!(r = WasmRunner0::<usize>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        (WASM_PAGE_SIZE as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        (((WASM_PAGE_SIZE as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        ((WASM_PAGE_SIZE as i32 >> 14) & ((1 << 7) - 1)) as u8,
        EXPR_I64_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        ATOMIC_PREFIX as u8,
        wasm_op as u8,
        element_size_log2_of(MachineRepresentation::Word64) as u8,
        0,
    ]));
    check_trap64_2!(
        Ptr::to(&mut r.call()),
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call())) & 0xFFFFFFFFFFFFFFFF"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i64_atomic_add(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_add_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_OOB_I64AtomicAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i64_atomic_and(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_OOB_I64AtomicAnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_and_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i64_atomic_exchange(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_OOB_I64AtomicExchange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_exchange_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i64_atomic_or(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_OOB_I64AtomicOr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_or_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i64_atomic_sub(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_SUB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_OOB_I64AtomicSub".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_sub_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i64_atomic_xor(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_XOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_OOB_I64AtomicXor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_xor_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i64_atomic_add(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_add_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_OOB_I64AtomicAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i64_atomic_and(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_AND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_AND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_OOB_I64AtomicAnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_and_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i64_atomic_exchange(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_OOB_I64AtomicExchange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_exchange_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i64_atomic_or(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_OR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_OR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_OOB_I64AtomicOr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_or_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i64_atomic_sub(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_SUB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_OOB_I64AtomicSub".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_sub_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest {
    pub unsafe fn test_body(&self) { run_wasm_oob_i64_atomic_xor(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_XOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_OOB_I64AtomicXor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 548)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 548), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_xor_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_oob_i64_atomic_add(execution_tier: TestExecutionTier) {
    run_u64_bin_op_oob(execution_tier, EXPR_I64_ATOMIC_ADD);
}

pub unsafe fn run_wasm_oob_i64_atomic_and(execution_tier: TestExecutionTier) {
    run_u64_bin_op_oob(execution_tier, EXPR_I64_ATOMIC_AND);
}

pub unsafe fn run_wasm_oob_i64_atomic_exchange(execution_tier: TestExecutionTier) {
    run_u64_bin_op_oob(execution_tier, EXPR_I64_ATOMIC_EXCHANGE);
}

pub unsafe fn run_wasm_oob_i64_atomic_or(execution_tier: TestExecutionTier) {
    run_u64_bin_op_oob(execution_tier, EXPR_I64_ATOMIC_OR);
}

pub unsafe fn run_wasm_oob_i64_atomic_sub(execution_tier: TestExecutionTier) {
    run_u64_bin_op_oob(execution_tier, EXPR_I64_ATOMIC_SUB);
}

pub unsafe fn run_wasm_oob_i64_atomic_xor(execution_tier: TestExecutionTier) {
    run_u64_bin_op_oob(execution_tier, EXPR_I64_ATOMIC_XOR);
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_EXCHANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_SUB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_XOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_AND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_EXCHANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_OR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_SUB_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_XOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest),
    pub setup: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_compare_exchange_trap(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I32AtomicCompareExchange_trap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 551)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 551), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 551), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange_trap_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest {
    pub unsafe fn test_body(&self) { run_wasm_i32_atomic_compare_exchange_trap(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I32AtomicCompareExchange_trap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 551)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 551), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 551), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange_trap_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i32_atomic_compare_exchange_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<u32, u32, u32>::construct(execution_tier));
    let memory = r.builder().add_memory_elems::<u32>((WASM_PAGE_SIZE / size_of::<u32>()) as u32, AddressType::I32);
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        (WASM_PAGE_SIZE as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        (((WASM_PAGE_SIZE as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        ((WASM_PAGE_SIZE as i32 >> 14) & ((1 << 7) - 1)) as u8,
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        ATOMIC_PREFIX as u8,
        EXPR_I32_ATOMIC_COMPARE_EXCHANGE as u8,
        element_size_log2_of(MachineRepresentation::Word32) as u8,
        0,
    ]));
    let range = ValueHelper::uint32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint32_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            r.builder().write_memory(memory.add(0), initial);
            check_trap_2!(
                Ptr::to(&mut r.call(i, j)),
                c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(i, j))) & 0xFFFFFFFF"
            );
        }
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_compare_exchange_trap(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_compare_exchange_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_I64AtomicCompareExchange_trap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 569)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 569), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 569), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_compare_exchange_trap_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest, base: WasmExecutionTestBase);

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest {
    pub unsafe fn test_body(&self) { run_wasm_i64_atomic_compare_exchange_trap(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_compare_exchange_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmAtomicsTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_I64AtomicCompareExchange_trap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 569)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 569), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".p(), 569), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest>(TestFactoryImpl::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_compare_exchange_trap_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_i64_atomic_compare_exchange_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<usize>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.builder().set_memory_shared();
    r.build(initializer_list::of(&[
        EXPR_I32_CONST as u8,
        (WASM_PAGE_SIZE as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        (((WASM_PAGE_SIZE as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        ((WASM_PAGE_SIZE as i32 >> 14) & ((1 << 7) - 1)) as u8,
        EXPR_I64_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_I64_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        ATOMIC_PREFIX as u8,
        EXPR_I64_ATOMIC_COMPARE_EXCHANGE as u8,
        element_size_log2_of(MachineRepresentation::Word64) as u8,
        0,
    ]));
    check_trap64_2!(
        Ptr::to(&mut r.call()),
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call())) & 0xFFFFFFFFFFFFFFFF"
    );
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTestVtable {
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
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest),
    pub delete: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest),
    pub set_up: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest),
    pub test_body: unsafe fn(*mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTestVtable {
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
