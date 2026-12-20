// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-atomics-unittest.cc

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
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{
    check_eq_2, check_eq_3, cmp_eq_impl, cmp_eq_impl_2, cmp_eq_impl_i32_2, cmp_eq_impl_u16, v8_fatal,
};
use crate::src::base::strong_alias::StrongAlias;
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
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner, CommonWasmRunnerU32U32, CommonWasmRunner_3, TestExecutionTier, TestingModuleBuilder,
    WasmRunnerBase, check_trap64_2, check_trap_2, test_execution_tier,
};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_atomics_utils::{
    add_u16, add_u32, add_u8, add_usize, and_u16, and_u32, and_u8, and_usize, compare_exchange_u16,
    compare_exchange_u32, compare_exchange_u8, exchange_u16, exchange_u32, exchange_u8, exchange_usize, or_u16, or_u32,
    or_u8, or_usize, sub_u16, sub_u32, sub_u8, sub_usize, xor_u16, xor_u32, xor_u8, xor_usize,
};
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner, WasmRunnerU32U32, WasmRunner_2};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn run_u32_bin_op(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u32, u32) -> u32>,
) {
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u32>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_GET as u8,
                0,
                ATOMIC_PREFIX as u8,
                wasm_op as u8,
                element_size_log2_of(MachineRepresentation::Word32) as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size: 8,
        },
    );
    let range = ValueHelper::uint32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint32_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::write_memory::<u32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            check_eq_2!(
                initial,
                CommonWasmRunner::<u32, u32>::call_5(r as *mut CommonWasmRunner<u32, u32>, j),
                c"initial == r.Call(j)"
            );
            let expected: u32 = rt::known(expected_op)(i, j);
            check_eq_2!(
                expected,
                TestingModuleBuilder::read_memory::<u32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0)
                ),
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
        rt::object!(r = WasmRunner_2::<u32>::construct(execution_tier));
        let memory = TestingModuleBuilder::add_memory_elems::<u32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            (WASM_PAGE_SIZE / size_of::<u32>()) as u32,
            AddressType::I32,
        );
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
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
                ] as *const [u8; 12] as *const u8,
                __size: 12,
            },
        );
        let range_2 = ValueHelper::uint32_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let initial = j;
            TestingModuleBuilder::write_memory::<u32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            check_eq_2!(
                initial,
                CommonWasmRunner_3::<u32>::call(r as *mut CommonWasmRunner_3<u32>),
                c"initial == r.Call()"
            );
            let expected: u32 = rt::known(expected_op)(j, i);
            check_eq_2!(
                expected,
                TestingModuleBuilder::read_memory::<u32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0)
                ),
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

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_add(test_execution_tier::LIFTOFF); }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_and(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_exchange(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_exchange_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_or(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_or_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_sub(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_xor(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_xor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_add(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_add_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_and(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_exchange(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_exchange_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_or(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_or_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_sub(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_xor(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                62,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_xor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicSubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicSubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_u16_bin_op(
    tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u16, u16) -> u16>,
) {
    rt::object!(r = WasmRunner::<u32, u32>::construct(tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u16>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_GET as u8,
                0,
                ATOMIC_PREFIX as u8,
                wasm_op as u8,
                element_size_log2_of(MachineRepresentation::Word16) as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size: 8,
        },
    );
    let range = ValueHelper::uint16_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint16_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::write_memory::<u16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = cmp_eq_impl_u16(
                initial,
                CommonWasmRunner::<u32, u32>::call_5(r as *mut CommonWasmRunner<u32, u32>, j as u32),
            );
            rt::check!(_cmp, v8_fatal, c"initial == r.Call(j)");
            let expected: u16 = rt::known(expected_op)(i, j);
            let _cmp = cmp_eq_impl(
                expected,
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"expected == r.builder().ReadMemory(&memory[0])");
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
        rt::object!(r = WasmRunner_2::<u32>::construct(tier));
        let memory = TestingModuleBuilder::add_memory_elems::<u16>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            (WASM_PAGE_SIZE / size_of::<u16>()) as u32,
            AddressType::I32,
        );
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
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
                ] as *const [u8; 12] as *const u8,
                __size: 12,
            },
        );
        let range_2 = ValueHelper::uint16_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let initial = j;
            TestingModuleBuilder::write_memory::<u16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = cmp_eq_impl_u16(initial, CommonWasmRunner_3::<u32>::call(r as *mut CommonWasmRunner_3<u32>));
            rt::check!(_cmp, v8_fatal, c"initial == r.Call()");
            let expected: u16 = rt::known(expected_op)(j, i);
            let _cmp = cmp_eq_impl(
                expected,
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_add16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_add16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicAdd16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_add16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_and16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_and16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicAnd16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_and16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_exchange16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_exchange16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicExchange16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_exchange16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_or16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_or16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicOr16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_or16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_sub16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_sub16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicSub16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_sub16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_xor16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_xor16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicXor16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_xor16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_add16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_add16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicAdd16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_add16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_and16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_and16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicAnd16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_and16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_exchange16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_exchange16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicExchange16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest>,
                >(TestFactoryImplVtable::<
                    RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest,
                >::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_exchange16_u_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_or16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_or16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicOr16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_or16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_sub16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_sub16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicSub16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_sub16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_xor16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_xor16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicXor16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_xor16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_u8_bin_op(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u8, u8) -> u8>,
) {
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_GET as u8,
                0,
                ATOMIC_PREFIX as u8,
                wasm_op as u8,
                element_size_log2_of(MachineRepresentation::Word8) as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size: 8,
        },
    );
    let range = ValueHelper::uint8_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint8_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::write_memory::<u8>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = cmp_eq_impl_u32(
                initial,
                CommonWasmRunner::<u32, u32>::call_5(r as *mut CommonWasmRunner<u32, u32>, j as u32),
            );
            rt::check!(_cmp, v8_fatal, c"initial == r.Call(j)");
            let expected: u8 = rt::known(expected_op)(i, j);
            let _cmp = cmp_eq_impl_2(
                expected,
                TestingModuleBuilder::read_memory::<u8>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"expected == r.builder().ReadMemory(&memory[0])");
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
        rt::object!(r = WasmRunner_2::<u32>::construct(execution_tier));
        let memory = TestingModuleBuilder::add_memory_elems_u8(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            WASM_PAGE_SIZE as u32,
            AddressType::I32,
        );
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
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
                ] as *const [u8; 12] as *const u8,
                __size: 12,
            },
        );
        let range_2 = ValueHelper::uint8_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let initial = j;
            TestingModuleBuilder::write_memory::<u8>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = cmp_eq_impl_u32(initial, CommonWasmRunner_3::<u32>::call(r as *mut CommonWasmRunner_3<u32>));
            rt::check!(_cmp, v8_fatal, c"initial == r.Call()");
            let expected: u8 = rt::known(expected_op)(j, i);
            let _cmp = cmp_eq_impl_2(
                expected,
                TestingModuleBuilder::read_memory::<u8>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_add8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_add8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicAdd8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_add8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_and8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_and8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicAnd8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_and8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_exchange8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_exchange8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicExchange8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_exchange8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_or8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_or8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicOr8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_or8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_sub8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_sub8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicSub8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_sub8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_xor8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_xor8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicXor8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_xor8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_add8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_add8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicAdd8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_add8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_and8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_and8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicAnd8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_and8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_exchange8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_exchange8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicExchange8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_exchange8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_or8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_or8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicOr8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_or8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_sub8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_sub8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicSub8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_sub8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_xor8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_xor8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicXor8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_xor8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_ADD8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_AND8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_EXCHANGE8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_OR8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_SUB8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_XOR8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_ADD8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_AND8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_EXCHANGE8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_OR8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_SUB8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_XOR8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAdd8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicAnd8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicExchange8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicOr8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicSub8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicXor8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAdd8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicAnd8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicExchange8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicOr8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicSub8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicXor8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_u64_bin_op(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(usize, usize) -> usize>,
) {
    rt::object!(r = WasmRunner::<usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_GET as u8,
                0,
                ATOMIC_PREFIX as u8,
                wasm_op as u8,
                element_size_log2_of(MachineRepresentation::Word64) as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size: 8,
        },
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::write_memory::<usize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            check_eq_3!(
                initial,
                CommonWasmRunner::<usize, usize>::call_6(r as *mut CommonWasmRunner<usize, usize>, j),
                c"initial == r.Call(j)"
            );
            let expected: usize = rt::known(expected_op)(i, j);
            check_eq_3!(
                expected,
                TestingModuleBuilder::read_memory::<usize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0)
                ),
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
        rt::object!(r = WasmRunner_2::<usize>::construct(execution_tier));
        let memory = TestingModuleBuilder::add_memory_elems::<usize>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
            AddressType::I32,
        );
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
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
                    0u8,
                ] as *const [u8; 17] as *const u8,
                __size: 17,
            },
        );
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let initial = j;
            TestingModuleBuilder::write_memory::<usize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            check_eq_3!(
                initial,
                CommonWasmRunner_3::<usize>::call(r as *mut CommonWasmRunner_3<usize>),
                c"initial == r.Call()"
            );
            let expected: usize = rt::known(expected_op)(j, i);
            check_eq_3!(
                expected,
                TestingModuleBuilder::read_memory::<usize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0)
                ),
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

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_add(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_add_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_and(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_exchange(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_exchange_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_or(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_or_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_sub(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_xor(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_xor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_add(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_add_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_and(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_exchange(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_exchange_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_or(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_or_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_sub(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_xor(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                206,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_xor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI64AtomicAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI64AtomicAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI64AtomicExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI64AtomicOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI64AtomicSubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI64AtomicXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI64AtomicAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI64AtomicAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI64AtomicExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI64AtomicOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI64AtomicSubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI64AtomicXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_compare_exchange(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicCompareExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    209,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                209,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                209,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_compare_exchange(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicCompareExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    209,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                209,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                209,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_atomic_compare_exchange(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerU32U32::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u32>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    let range = ValueHelper::uint32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint32_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::write_memory::<u32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            check_eq_2!(
                initial,
                CommonWasmRunnerU32U32::call_3(r as *mut CommonWasmRunnerU32U32, i, j),
                c"initial == r.Call(i, j)"
            );
            let expected = compare_exchange_u32(initial, i, j);
            check_eq_2!(
                expected,
                TestingModuleBuilder::read_memory::<u32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0)
                ),
                c"expected == r.builder().ReadMemory(&memory[0])"
            );
        }
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_compare_exchange16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE16_U_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicCompareExchange16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    229,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                229,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i32_atomic_compare_exchange16_u(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE16_U_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicCompareExchange16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    229,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                229,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_atomic_compare_exchange16_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerU32U32::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u16>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    let range = ValueHelper::uint16_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint16_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::write_memory::<u16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = cmp_eq_impl_u16(
                initial,
                CommonWasmRunnerU32U32::call_3(r as *mut CommonWasmRunnerU32U32, i as u32, j as u32),
            );
            rt::check!(_cmp, v8_fatal, c"initial == r.Call(i, j)");
            let expected = compare_exchange_u16(initial, i, j);
            let _cmp = cmp_eq_impl(
                expected,
                TestingModuleBuilder::read_memory::<u16>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_compare_exchange8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE8_U_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicCompareExchange8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    249,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                249,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_compare_exchange8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE8_U_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicCompareExchange8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    249,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                249,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_atomic_compare_exchange8_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerU32U32::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    let range = ValueHelper::uint8_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint8_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::write_memory::<u8>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = cmp_eq_impl_u32(
                initial,
                CommonWasmRunnerU32U32::call_3(r as *mut CommonWasmRunnerU32U32, i as u32, j as u32),
            );
            rt::check!(_cmp, v8_fatal, c"initial == r.Call(i, j)");
            let expected = compare_exchange_u8(initial, i, j);
            let _cmp = cmp_eq_impl_2(
                expected,
                TestingModuleBuilder::read_memory::<u8>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchange8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchange8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i32_atomic_compare_exchange_fail(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange_fail_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicCompareExchange_fail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                268,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange_fail_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i32_atomic_compare_exchange_fail(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange_fail_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicCompareExchange_fail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                268,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange_fail_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_atomic_compare_exchange_fail(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerU32U32::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u32>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    // The original value at the memory location.
    let old_val: u32 = 4;
    // The value we use as the expected value for the compare-exchange so that it
    // fails.
    let expected: u32 = 6;
    // The new value for the compare-exchange.
    let new_val: u32 = 5;
    TestingModuleBuilder::write_memory::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        old_val,
    );
    check_eq_2!(
        old_val,
        CommonWasmRunnerU32U32::call_3(r as *mut CommonWasmRunnerU32U32, expected, new_val),
        c"old_val == r.Call(expected, new_val)"
    );
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeFailTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeFailTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_load(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    289,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                289,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                289,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_load(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    289,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                289,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                289,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_atomic_load(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u32>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                ATOMIC_PREFIX as u8,
                EXPR_I32_ATOMIC_LOAD as u8,
                element_size_log2_of(MachineRepresentation::Word32) as u8,
                0,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let range = ValueHelper::uint32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        TestingModuleBuilder::write_memory::<u32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.add(0),
            expected,
        );
        check_eq_2!(
            expected,
            CommonWasmRunner_3::<u32>::call(r as *mut CommonWasmRunner_3<u32>),
            c"expected == r.Call()"
        );
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_load16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicLoad16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    304,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                304,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                304,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_load16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicLoad16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    304,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                304,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                304,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_atomic_load16_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u16>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                ATOMIC_PREFIX as u8,
                EXPR_I32_ATOMIC_LOAD16_U as u8,
                element_size_log2_of(MachineRepresentation::Word16) as u8,
                0,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let range = ValueHelper::uint16_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        TestingModuleBuilder::write_memory::<u16>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.add(0),
            expected,
        );
        let _cmp = cmp_eq_impl_u16(expected, CommonWasmRunner_3::<u32>::call(r as *mut CommonWasmRunner_3<u32>));
        rt::check!(_cmp, v8_fatal, c"expected == r.Call()");
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_load8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicLoad8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_load8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicLoad8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_atomic_load8_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                ATOMIC_PREFIX as u8,
                EXPR_I32_ATOMIC_LOAD8_U as u8,
                element_size_log2_of(MachineRepresentation::Word8) as u8,
                0,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let range = ValueHelper::uint8_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        TestingModuleBuilder::write_memory::<u8>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.add(0),
            expected,
        );
        let _cmp = cmp_eq_impl_u32(expected, CommonWasmRunner_3::<u32>::call(r as *mut CommonWasmRunner_3<u32>));
        rt::check!(_cmp, v8_fatal, c"expected == r.Call()");
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoad8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoad8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_store_load(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_load_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicStoreLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                333,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_store_load(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_load_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicStoreLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                333,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_atomic_store_load(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u32>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 14] as *const u8,
            __size: 14,
        },
    );
    let range = ValueHelper::uint32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        check_eq_2!(
            expected,
            CommonWasmRunner::<u32, u32>::call_5(r as *mut CommonWasmRunner<u32, u32>, i),
            c"expected == r.Call(i)"
        );
        check_eq_2!(
            expected,
            TestingModuleBuilder::read_memory::<u32>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
            c"expected == r.builder().ReadMemory(&memory[0])"
        );
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_store_load16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_load16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicStoreLoad16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    352,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                352,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                352,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest>,
                >(TestFactoryImplVtable::<
                    RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest,
                >::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_load16_u_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_store_load16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_load16_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicStoreLoad16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    352,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                352,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                352,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_load16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_atomic_store_load16_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u16>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 14] as *const u8,
            __size: 14,
        },
    );
    let range = ValueHelper::uint16_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        let _cmp = cmp_eq_impl_u16(
            expected,
            CommonWasmRunner::<u32, u32>::call_5(r as *mut CommonWasmRunner<u32, u32>, i as u32),
        );
        rt::check!(_cmp, v8_fatal, c"expected == r.Call(i)");
        let _cmp = cmp_eq_impl(
            expected,
            TestingModuleBuilder::read_memory::<u16>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        );
        rt::check!(_cmp, v8_fatal, c"expected == r.builder().ReadMemory(&memory[0])");
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_store_load8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_load8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicStoreLoad8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    371,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                371,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_load8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_store_load8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_load8_u_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicStoreLoad8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    371,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                371,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest>,
                >(TestFactoryImplVtable::<
                    RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest,
                >::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_load8_u_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_atomic_store_load8_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 14] as *const u8,
            __size: 14,
        },
    );
    let range = ValueHelper::uint8_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        let _cmp = cmp_eq_impl_u32(
            expected,
            CommonWasmRunner::<u32, u32>::call_5(r as *mut CommonWasmRunner<u32, u32>, i as u32),
        );
        rt::check!(_cmp, v8_fatal, c"expected == r.Call(i)");
        let _cmp = cmp_eq_impl_2(
            i,
            TestingModuleBuilder::read_memory::<u8>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        );
        rt::check!(_cmp, v8_fatal, c"i == r.builder().ReadMemory(&memory[0])");
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_LOAD8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_LOAD8_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreLoad8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreLoad8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_store_parameter(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_PARAMETER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_parameter_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_PARAMETER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicStoreParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    389,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                389,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_parameter_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_store_parameter(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_PARAMETER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_parameter_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_PARAMETER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicStoreParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    389,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                389,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_parameter_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_atomic_store_parameter(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<u32, u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u32>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 16] as *const u8,
            __size: 16,
        },
    );
    let _cmp = cmp_eq_impl_i32_2(10, CommonWasmRunner::<u32, u32>::call_5(r as *mut CommonWasmRunner<u32, u32>, 10));
    rt::check!(_cmp, v8_fatal, c"10 == r.Call(10)");
    let _cmp = cmp_eq_impl_i32_2(
        20,
        TestingModuleBuilder::read_memory::<u32>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
    );
    rt::check!(_cmp, v8_fatal, c"20 == r.builder().ReadMemory(&memory[0])");
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_PARAMETER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_PARAMETER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreParameterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreParameterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_atomic_fence(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_FENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_atomic_fence_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_FENCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_AtomicFence".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    404,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                404,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                404,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest>::new_run_wasm_atomics_test_run_wasm_liftoff_atomic_fence_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_atomic_fence(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_FENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_atomic_fence_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_FENCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_AtomicFence".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    404,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                404,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                404,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest>::new_run_wasm_atomics_test_run_wasm_turbofan_atomic_fence_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_atomic_fence(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<u32>::construct(execution_tier));
    // Note that this test specifically doesn't use a shared memory, as the fence
    // instruction does not target a particular linear memory. It may occur in
    // modules which declare no memory, or a non-shared memory, without causing a
    // validation error.

    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                ATOMIC_PREFIX as u8,
                EXPR_ATOMIC_FENCE as u8,
                0,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 5] as *const u8,
            __size: 5,
        },
    );
    let _cmp = cmp_eq_impl_i32_2(0, CommonWasmRunner_3::<u32>::call(r as *mut CommonWasmRunner_3<u32>));
    rt::check!(_cmp, v8_fatal, c"0 == r.Call()");
}

impl RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_FENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_FENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffAtomicFenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanAtomicFenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_store_no_considered_effectful(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_atomic_store_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_AtomicStoreNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    415,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                415,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                415,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest>::new_run_wasm_atomics_test_run_wasm_liftoff_atomic_store_no_considered_effectful_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_store_no_considered_effectful(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_atomic_store_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_AtomicStoreNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    415,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                415,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                415,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest>::new_run_wasm_atomics_test_run_wasm_turbofan_atomic_store_no_considered_effectful_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_atomic_store_no_considered_effectful(execution_tier: TestExecutionTier) {
    // Use {Load} instead of {trapping_load}.
    rt::object!(
        scope_wasm_enforce_bounds_checks =
            FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_enforce_bounds_checks, true)
    );
    rt::object!(r = WasmRunner_2::<u32>::construct(execution_tier));
    TestingModuleBuilder::add_memory_elems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<i32>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 14] as *const u8,
            __size: 14,
        },
    );
    let _cmp = cmp_eq_impl_i32_2(1, CommonWasmRunner_3::<u32>::call(r as *mut CommonWasmRunner_3<u32>));
    rt::check!(_cmp, v8_fatal, c"1 == r.Call()");
}

impl RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_no_effect_test(execution_tier: TestExecutionTier, wasm_op: WasmOpcode) {
    // Use {Load} instead of {trapping_load}.
    rt::object!(
        scope_wasm_enforce_bounds_checks =
            FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_enforce_bounds_checks, true)
    );
    rt::object!(r = WasmRunner_2::<u32>::construct(execution_tier));
    TestingModuleBuilder::add_memory_elems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<i32>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 15] as *const u8,
            __size: 15,
        },
    );
    let _cmp = cmp_eq_impl_i32_2(1, CommonWasmRunner_3::<u32>::call(r as *mut CommonWasmRunner_3<u32>));
    rt::check!(_cmp, v8_fatal, c"1 == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_add_no_considered_effectful(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_atomic_add_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_AtomicAddNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    442,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                442,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                442,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest>::new_run_wasm_atomics_test_run_wasm_liftoff_atomic_add_no_considered_effectful_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_add_no_considered_effectful(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_atomic_add_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_AtomicAddNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    442,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                442,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                442,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest>::new_run_wasm_atomics_test_run_wasm_turbofan_atomic_add_no_considered_effectful_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_atomic_add_no_considered_effectful(execution_tier: TestExecutionTier) {
    run_no_effect_test(execution_tier, EXPR_I32_ATOMIC_ADD);
}

impl RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_exchange_no_considered_effectful(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_atomic_exchange_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_AtomicExchangeNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    446,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                446,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest>::new_run_wasm_atomics_test_run_wasm_liftoff_atomic_exchange_no_considered_effectful_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_exchange_no_considered_effectful(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_atomic_exchange_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_AtomicExchangeNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    446,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                446,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                446,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest>::new_run_wasm_atomics_test_run_wasm_turbofan_atomic_exchange_no_considered_effectful_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_atomic_exchange_no_considered_effectful(execution_tier: TestExecutionTier) {
    run_no_effect_test(execution_tier, EXPR_I32_ATOMIC_EXCHANGE);
}

impl RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_compare_exchange_no_considered_effectful(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_atomic_compare_exchange_no_considered_effectful_test_test_info()
 {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    450,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                450,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest,
                    >::new_run_wasm_atomics_test_run_wasm_liftoff_atomic_compare_exchange_no_considered_effectful_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_compare_exchange_no_considered_effectful(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_atomic_compare_exchange_no_considered_effectful_test_test_info()
 {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    450,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                450,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest,
                    >::new_run_wasm_atomics_test_run_wasm_turbofan_atomic_compare_exchange_no_considered_effectful_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_atomic_compare_exchange_no_considered_effectful(execution_tier: TestExecutionTier) {
    // Use {Load} instead of {trapping_load}.
    rt::object!(
        scope_wasm_enforce_bounds_checks =
            FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_enforce_bounds_checks, true)
    );
    rt::object!(r = WasmRunner_2::<u32>::construct(execution_tier));
    TestingModuleBuilder::add_memory_elems::<i32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<i32>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                load_store_opcode_of(MachineType::Int32(), false) as u8,
                0u8,
                0u8,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_CONST as u8,
                30 & (1u8 << 7).wrapping_sub(1),
                ATOMIC_PREFIX as u8,
                EXPR_I32_ATOMIC_COMPARE_EXCHANGE as u8,
                element_size_log2_of(MachineRepresentation::Word32) as u8,
                0u8,
                EXPR_DROP as u8,
                EXPR_I32_EQZ as u8,
            ] as *const [u8; 17] as *const u8,
            __size: 17,
        },
    );
    let _cmp = cmp_eq_impl_i32_2(1, CommonWasmRunner_3::<u32>::call(r as *mut CommonWasmRunner_3<u32>));
    rt::check!(_cmp, v8_fatal, c"1 == r.Call()");
}

impl RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
        type_info: std::ptr::null(),
        slots: RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTestVtable {
            destroy: RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomicsTestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
        type_info: std::ptr::null(),
        slots: RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTestVtable {
            destroy: RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomicsTestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_load_trap(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicLoad_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    464,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                464,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                464,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_load_trap(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicLoad_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    464,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                464,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                464,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_atomic_load_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<u32>::construct(execution_tier));
    TestingModuleBuilder::add_memory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        AddressType::I32,
        optional::<usize>::new_2(),
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (WASM_PAGE_SIZE as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((WASM_PAGE_SIZE as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((WASM_PAGE_SIZE as i32 >> 14) & ((1 << 7) - 1)) as u8,
                ATOMIC_PREFIX as u8,
                EXPR_I32_ATOMIC_LOAD as u8,
                element_size_log2_of(MachineRepresentation::Word32) as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size: 8,
        },
    );
    check_trap_2!(
        &CommonWasmRunner_3::<u32>::call(r as *mut CommonWasmRunner_3<u32>),
        c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call())) & 0xFFFFFFFF"
    );
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_TRAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_TRAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_load_trap(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_load_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64AtomicLoad_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    473,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                473,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                473,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_load_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_load_trap(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_load_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64AtomicLoad_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    473,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                473,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                473,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_load_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_atomic_load_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<usize>::construct(execution_tier));
    TestingModuleBuilder::add_memory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        AddressType::I32,
        optional::<usize>::new_2(),
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (WASM_PAGE_SIZE as u8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((WASM_PAGE_SIZE as i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                ((WASM_PAGE_SIZE as i32 >> 14) & ((1 << 7) - 1)) as u8,
                ATOMIC_PREFIX as u8,
                EXPR_I64_ATOMIC_LOAD as u8,
                element_size_log2_of(MachineRepresentation::Word64) as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size: 8,
        },
    );
    check_trap64_2!(
        &CommonWasmRunner_3::<usize>::call(r as *mut CommonWasmRunner_3<usize>),
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call())) & 0xFFFFFFFFFFFFFFFF"
    );
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_TRAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_TRAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI64AtomicLoadTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI64AtomicLoadTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_store_trap(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicStore_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    482,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                482,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                482,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_store_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_store_trap(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicStore_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    482,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                482,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                482,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_store_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_atomic_store_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<u32>::construct(execution_tier));
    TestingModuleBuilder::add_memory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        AddressType::I32,
        optional::<usize>::new_2(),
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    check_trap_2!(
        &CommonWasmRunner_3::<u32>::call(r as *mut CommonWasmRunner_3<u32>),
        c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call())) & 0xFFFFFFFF"
    );
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_STORE_TRAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_STORE_TRAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicStoreTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicStoreTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_store_trap(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_store_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64AtomicStore_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    493,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                493,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                493,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_store_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_store_trap(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_store_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64AtomicStore_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    493,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                493,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                493,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_store_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_atomic_store_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<u32>::construct(execution_tier));
    TestingModuleBuilder::add_memory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        AddressType::I32,
        optional::<usize>::new_2(),
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    check_trap_2!(
        &CommonWasmRunner_3::<u32>::call(r as *mut CommonWasmRunner_3<u32>),
        c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call())) & 0xFFFFFFFF"
    );
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_TRAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_TRAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI64AtomicStoreTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI64AtomicStoreTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_load_not_opt_out(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_NOT_OPT_OUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load_not_opt_out_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_NOT_OPT_OUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicLoad_NotOptOut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    504,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                504,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                504,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_load_not_opt_out_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_atomic_load_not_opt_out(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_NOT_OPT_OUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load_not_opt_out_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_NOT_OPT_OUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicLoad_NotOptOut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    504,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                504,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                504,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_load_not_opt_out_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_atomic_load_not_opt_out(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<u32>::construct(execution_tier));
    TestingModuleBuilder::add_memory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        AddressType::I32,
        optional::<usize>::new_2(),
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 11] as *const u8,
            __size: 11,
        },
    );
    check_trap_2!(
        &CommonWasmRunner_3::<u32>::call(r as *mut CommonWasmRunner_3<u32>),
        c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call())) & 0xFFFFFFFF"
    );
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_LOAD_NOT_OPT_OUT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_LOAD_NOT_OPT_OUT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicLoadNotOptOutTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicLoadNotOptOutTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_u32_bin_op_oob(execution_tier: TestExecutionTier, wasm_op: WasmOpcode) {
    rt::object!(r = WasmRunner_2::<u32>::construct(execution_tier));
    TestingModuleBuilder::add_memory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        AddressType::I32,
        optional::<usize>::new_2(),
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    check_trap_2!(
        &CommonWasmRunner_3::<u32>::call(r as *mut CommonWasmRunner_3<u32>),
        c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call())) & 0xFFFFFFFF"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i32_atomic_add(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_add_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_OOB_I32AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i32_atomic_and(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_OOB_I32AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i32_atomic_exchange(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_OOB_I32AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_exchange_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i32_atomic_or(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_OR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_OOB_I32AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_or_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i32_atomic_sub(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_OOB_I32AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i32_atomic_xor(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I32_ATOMIC_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_OOB_I32AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i32_atomic_xor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i32_atomic_add(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_add_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_OOB_I32AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i32_atomic_and(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_OOB_I32AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i32_atomic_exchange(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_EXCHANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_OOB_I32AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest>,
                >(TestFactoryImplVtable::<
                    RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest,
                >::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_exchange_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i32_atomic_or(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_OR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_OOB_I32AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_or_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i32_atomic_sub(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_OOB_I32AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i32_atomic_xor(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I32_ATOMIC_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_OOB_I32AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i32_atomic_xor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_ADD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_AND_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_EXCHANGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_OR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_SUB_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI32_ATOMIC_XOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_ADD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_AND_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_EXCHANGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_OR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_SUB_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI32_ATOMIC_XOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicSubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffOOBI32AtomicXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicSubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanOOBI32AtomicXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_u64_bin_op_oob(execution_tier: TestExecutionTier, wasm_op: WasmOpcode) {
    rt::object!(r = WasmRunner_2::<usize>::construct(execution_tier));
    TestingModuleBuilder::add_memory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        AddressType::I32,
        optional::<usize>::new_2(),
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    check_trap64_2!(
        &CommonWasmRunner_3::<usize>::call(r as *mut CommonWasmRunner_3<usize>),
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call())) & 0xFFFFFFFFFFFFFFFF"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i64_atomic_add(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_add_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_OOB_I64AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i64_atomic_and(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_OOB_I64AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i64_atomic_exchange(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_OOB_I64AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_exchange_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i64_atomic_or(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_OR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_OOB_I64AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_or_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i64_atomic_sub(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_OOB_I64AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i64_atomic_xor(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOB_I64_ATOMIC_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_OOB_I64AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_liftoff_oob_i64_atomic_xor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i64_atomic_add(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_add_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_OOB_I64AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i64_atomic_and(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_OOB_I64AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i64_atomic_exchange(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_OOB_I64AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest>,
                >(TestFactoryImplVtable::<
                    RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest,
                >::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_exchange_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i64_atomic_or(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_OR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_OOB_I64AtomicOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_or_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i64_atomic_sub(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_OOB_I64AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_oob_i64_atomic_xor(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOB_I64_ATOMIC_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_OOB_I64AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    548,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                548,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest>::new_run_wasm_atomics_test_run_wasm_turbofan_oob_i64_atomic_xor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_ADD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_AND_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_EXCHANGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_OR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_SUB_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_OOBI64_ATOMIC_XOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_ADD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_AND_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_EXCHANGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_OR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_SUB_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_OOBI64_ATOMIC_XOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicSubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffOOBI64AtomicXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicSubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanOOBI64AtomicXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i32_atomic_compare_exchange_trap(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32AtomicCompareExchange_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    551,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                551,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                551,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i32_atomic_compare_exchange_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i32_atomic_compare_exchange_trap(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32AtomicCompareExchange_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    551,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                551,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                551,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i32_atomic_compare_exchange_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_atomic_compare_exchange_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerU32U32::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u32>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    let range = ValueHelper::uint32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i;
        let range_2 = ValueHelper::uint32_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            TestingModuleBuilder::write_memory::<u32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            check_trap_2!(
                &CommonWasmRunnerU32U32::call_3(r as *mut CommonWasmRunnerU32U32, i, j),
                c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(i, j))) & 0xFFFFFFFF"
            );
        }
    }
}

impl RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I32_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I32_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI32AtomicCompareExchangeTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI32AtomicCompareExchangeTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange_trap(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_compare_exchange_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64AtomicCompareExchange_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    569,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                569,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                569,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest>::new_run_wasm_atomics_test_run_wasm_liftoff_i64_atomic_compare_exchange_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange_trap(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_compare_exchange_trap_test_test_info() {
    *RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasmAtomicsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64AtomicCompareExchange_trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    569,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                569,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics-unittest.cc".as_ptr(),
                569,
            ),
            UniquePtrRunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest>>(TestFactoryImplVtable::<RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest>::new_run_wasm_atomics_test_run_wasm_turbofan_i64_atomic_compare_exchange_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_atomic_compare_exchange_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<usize>::construct(execution_tier));
    TestingModuleBuilder::add_memory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        StrongAlias::<SharedFlagTag, bool>::from_move(false),
        AddressType::I32,
        optional::<usize>::new_2(),
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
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
            ] as *const [u8; 12] as *const u8,
            __size: 12,
        },
    );
    check_trap64_2!(
        &CommonWasmRunner_3::<usize>::call(r as *mut CommonWasmRunner_3<usize>),
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call())) & 0xFFFFFFFFFFFFFFFF"
    );
}

impl RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM_ATOMICS_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_TRAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTestVtable {
        destroy: RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmLiftoffI64AtomicCompareExchangeTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTestVtable {
        destroy: RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomicsTestRunWasmTurbofanI64AtomicCompareExchangeTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
