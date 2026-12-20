// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-atomics64-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest,
    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{
    check_eq_2, check_eq_3, cmp_eq_impl_7, cmp_eq_impl_8, cmp_eq_impl_i32_2, cmp_eq_impl_u16, cmp_eq_impl_usize,
    v8_fatal,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, element_size_log2_of};
use crate::src::copies::base::logging::{cmp_eq_impl_u32, cmp_eq_impl_u8_u8, cmp_eq_impl_usize_2};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::wasm_constants::WASM_PAGE_SIZE;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::{
    ATOMIC_PREFIX, EXPR_DROP, EXPR_I32_CONST, EXPR_I32_CONVERT_I64, EXPR_I64_ATOMIC_ADD, EXPR_I64_ATOMIC_ADD16_U,
    EXPR_I64_ATOMIC_ADD32_U, EXPR_I64_ATOMIC_ADD8_U, EXPR_I64_ATOMIC_AND, EXPR_I64_ATOMIC_AND16_U,
    EXPR_I64_ATOMIC_AND32_U, EXPR_I64_ATOMIC_AND8_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE,
    EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U,
    EXPR_I64_ATOMIC_EXCHANGE, EXPR_I64_ATOMIC_EXCHANGE16_U, EXPR_I64_ATOMIC_EXCHANGE32_U, EXPR_I64_ATOMIC_EXCHANGE8_U,
    EXPR_I64_ATOMIC_LOAD, EXPR_I64_ATOMIC_LOAD16_U, EXPR_I64_ATOMIC_LOAD32_U, EXPR_I64_ATOMIC_LOAD8_U,
    EXPR_I64_ATOMIC_OR, EXPR_I64_ATOMIC_OR16_U, EXPR_I64_ATOMIC_OR32_U, EXPR_I64_ATOMIC_OR8_U, EXPR_I64_ATOMIC_STORE,
    EXPR_I64_ATOMIC_STORE16_U, EXPR_I64_ATOMIC_STORE32_U, EXPR_I64_ATOMIC_STORE8_U, EXPR_I64_ATOMIC_SUB,
    EXPR_I64_ATOMIC_SUB16_U, EXPR_I64_ATOMIC_SUB32_U, EXPR_I64_ATOMIC_SUB8_U, EXPR_I64_ATOMIC_XOR,
    EXPR_I64_ATOMIC_XOR16_U, EXPR_I64_ATOMIC_XOR32_U, EXPR_I64_ATOMIC_XOR8_U, EXPR_I64_CONST, EXPR_I64_EQ,
    EXPR_I64_EQZ, EXPR_I64_ROR, EXPR_LOCAL_GET, WasmOpcode,
};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::common::wasm::wasm_macro_gen::load_store_opcode_of;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner, CommonWasmRunner0, CommonWasmRunner2, TestExecutionTier, TestingModuleBuilder, WasmRunnerBase,
    test_execution_tier,
};
use crate::test_::unittests::copies::src::base::logging;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_usize_u8;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_atomics_utils::{
    add_u16, add_u32, add_u8, add_usize, and_u16, and_u32, and_u8, and_usize, compare_exchange_u16,
    compare_exchange_u32, compare_exchange_u8, compare_exchange_usize, exchange_u16, exchange_u32, exchange_u8,
    exchange_usize, or_u16, or_u32, or_u8, or_usize, sub_u16, sub_u32, sub_u8, sub_usize, xor_u16, xor_u32, xor_u8,
    xor_usize,
};
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner, WasmRunner0, WasmRunner2};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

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
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            ATOMIC_PREFIX as u8,
            wasm_op as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
        ]),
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
                CommonWasmRunner::<usize, usize>::call(r as *mut CommonWasmRunner<usize, usize>, j),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_add(test_execution_tier::LIFTOFF); }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicAdd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 41)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_add_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_and(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicAnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 41)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_and_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_exchange(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicExchange".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 41)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_exchange_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_or(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicOr".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 41)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_or_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_sub(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicSub".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 41)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_sub_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_xor(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicXor".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 41)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_xor_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_add(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmTurbofan_I64AtomicAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                41,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest>,
                    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest,
                >(TestFactoryImpl::<
                    RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest,
                >::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_and(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_and_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmTurbofan_I64AtomicAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                41,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest>,
                    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest,
                >(TestFactoryImpl::<
                    RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest,
                >::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_and_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_exchange(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_exchange_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicExchange".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 41)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_exchange_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_or(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_or_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicOr".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 41)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 41), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_or_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_sub(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_sub_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmTurbofan_I64AtomicSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                41,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest>,
                    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest,
                >(TestFactoryImpl::<
                    RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest,
                >::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_sub_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_xor(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_xor_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmTurbofan_I64AtomicXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                41,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                41,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest>,
                    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest,
                >(TestFactoryImpl::<
                    RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest,
                >::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_xor_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_atomic_add(execution_tier: TestExecutionTier) {
    run_u64_bin_op(execution_tier, EXPR_I64_ATOMIC_ADD, Some(add_usize));
}

pub unsafe fn run_wasm_i64_atomic_and(execution_tier: TestExecutionTier) {
    run_u64_bin_op(execution_tier, EXPR_I64_ATOMIC_AND, Some(and_usize));
}

pub unsafe fn run_wasm_i64_atomic_exchange(execution_tier: TestExecutionTier) {
    run_u64_bin_op(execution_tier, EXPR_I64_ATOMIC_EXCHANGE, Some(exchange_usize));
}

pub unsafe fn run_wasm_i64_atomic_or(execution_tier: TestExecutionTier) {
    run_u64_bin_op(execution_tier, EXPR_I64_ATOMIC_OR, Some(or_usize));
}

pub unsafe fn run_wasm_i64_atomic_sub(execution_tier: TestExecutionTier) {
    run_u64_bin_op(execution_tier, EXPR_I64_ATOMIC_SUB, Some(sub_usize));
}

pub unsafe fn run_wasm_i64_atomic_xor(execution_tier: TestExecutionTier) {
    run_u64_bin_op(execution_tier, EXPR_I64_ATOMIC_XOR, Some(xor_usize));
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest),
    pub setup: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest),
    pub setup: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest),
    pub setup: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest),
    pub setup: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest),
    pub setup: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest),
    pub setup: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_u32_bin_op(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u32, u32) -> u32>,
) {
    rt::object!(r = WasmRunner::<usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u32>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            ATOMIC_PREFIX as u8,
            wasm_op as u8,
            element_size_log2_of(MachineRepresentation::Word32) as u8,
            0,
        ]),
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
            let _cmp = cmp_eq_impl_u32(
                initial,
                CommonWasmRunner::<usize, usize>::call(r as *mut CommonWasmRunner<usize, usize>, j as usize),
            );
            rt::check!(_cmp, v8_fatal, c"initial == r.Call(j)");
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_add32_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_add32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicAdd32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 69)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_add32_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_and32_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_and32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicAnd32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 69)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_and32_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_exchange32_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_exchange32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicExchange32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 69)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_exchange32_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_or32_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_or32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_I64AtomicOr32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                69,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                69,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest>,
                    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest,
                >(TestFactoryImpl::<
                    RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest,
                >::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_or32_u_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_sub32_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_sub32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicSub32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 69)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_sub32_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_xor32_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_xor32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicXor32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 69)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_xor32_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_add32_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicAdd32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 69)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add32_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_and32_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_and32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicAnd32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 69)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_and32_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_exchange32_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_exchange32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicExchange32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 69)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_exchange32_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_or32_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_or32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicOr32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 69)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_or32_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_sub32_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_sub32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicSub32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 69)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_sub32_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_xor32_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_xor32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicXor32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 69)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 69), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_xor32_u_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_add32_u(execution_tier: TestExecutionTier) {
    run_u32_bin_op(execution_tier, EXPR_I64_ATOMIC_ADD32_U, Some(add_u32));
}

pub unsafe fn run_wasm_i64_atomic_and32_u(execution_tier: TestExecutionTier) {
    run_u32_bin_op(execution_tier, EXPR_I64_ATOMIC_AND32_U, Some(and_u32));
}

pub unsafe fn run_wasm_i64_atomic_exchange32_u(execution_tier: TestExecutionTier) {
    run_u32_bin_op(execution_tier, EXPR_I64_ATOMIC_EXCHANGE32_U, Some(exchange_u32));
}

pub unsafe fn run_wasm_i64_atomic_or32_u(execution_tier: TestExecutionTier) {
    run_u32_bin_op(execution_tier, EXPR_I64_ATOMIC_OR32_U, Some(or_u32));
}

pub unsafe fn run_wasm_i64_atomic_sub32_u(execution_tier: TestExecutionTier) {
    run_u32_bin_op(execution_tier, EXPR_I64_ATOMIC_SUB32_U, Some(sub_u32));
}

pub unsafe fn run_wasm_i64_atomic_xor32_u(execution_tier: TestExecutionTier) {
    run_u32_bin_op(execution_tier, EXPR_I64_ATOMIC_XOR32_U, Some(xor_u32));
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_u16_bin_op(
    tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u16, u16) -> u16>,
) {
    rt::object!(r = WasmRunner::<usize, usize>::construct(tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u16>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            ATOMIC_PREFIX as u8,
            wasm_op as u8,
            element_size_log2_of(MachineRepresentation::Word16) as u8,
            0,
        ]),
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
            let _cmp = cmp_eq_impl_usize_2(
                initial,
                CommonWasmRunner::<usize, usize>::call(r as *mut CommonWasmRunner<usize, usize>, j as usize),
            );
            rt::check!(_cmp, v8_fatal, c"initial == r.Call(j)");
            let expected: u16 = rt::known(expected_op)(i, j);
            let _cmp = cmp_eq_impl_7(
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
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_add16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_add16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicAdd16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 97)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_add16_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_and16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_and16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicAnd16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 97)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_and16_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_exchange16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_exchange16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicExchange16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 97)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_exchange16_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_or16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_or16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_I64AtomicOr16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                97,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                97,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest>,
                    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest,
                >(TestFactoryImpl::<
                    RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest,
                >::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_or16_u_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_sub16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_sub16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicSub16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 97)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_sub16_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_xor16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_xor16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicXor16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 97)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_xor16_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_add16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicAdd16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 97)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add16_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_and16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_and16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicAnd16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 97)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_and16_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_exchange16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_exchange16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicExchange16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 97)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_exchange16_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_or16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_or16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicOr16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 97)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_or16_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_sub16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_sub16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicSub16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 97)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_sub16_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_xor16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_xor16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicXor16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 97)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 97), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_xor16_u_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_add16_u(execution_tier: TestExecutionTier) {
    run_u16_bin_op(execution_tier, EXPR_I64_ATOMIC_ADD16_U, Some(add_u16));
}

pub unsafe fn run_wasm_i64_atomic_and16_u(execution_tier: TestExecutionTier) {
    run_u16_bin_op(execution_tier, EXPR_I64_ATOMIC_AND16_U, Some(and_u16));
}

pub unsafe fn run_wasm_i64_atomic_exchange16_u(execution_tier: TestExecutionTier) {
    run_u16_bin_op(execution_tier, EXPR_I64_ATOMIC_EXCHANGE16_U, Some(exchange_u16));
}

pub unsafe fn run_wasm_i64_atomic_or16_u(execution_tier: TestExecutionTier) {
    run_u16_bin_op(execution_tier, EXPR_I64_ATOMIC_OR16_U, Some(or_u16));
}

pub unsafe fn run_wasm_i64_atomic_sub16_u(execution_tier: TestExecutionTier) {
    run_u16_bin_op(execution_tier, EXPR_I64_ATOMIC_SUB16_U, Some(sub_u16));
}

pub unsafe fn run_wasm_i64_atomic_xor16_u(execution_tier: TestExecutionTier) {
    run_u16_bin_op(execution_tier, EXPR_I64_ATOMIC_XOR16_U, Some(xor_u16));
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_u8_bin_op(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    expected_op: Option<unsafe fn(u8, u8) -> u8>,
) {
    rt::object!(r = WasmRunner::<usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            ATOMIC_PREFIX as u8,
            wasm_op as u8,
            element_size_log2_of(MachineRepresentation::Word8) as u8,
            0,
        ]),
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
            let _cmp = cmp_eq_impl_usize_u8(
                initial,
                CommonWasmRunner::<usize, usize>::call(r as *mut CommonWasmRunner<usize, usize>, j as usize),
            );
            rt::check!(_cmp, v8_fatal, c"initial == r.Call(j)");
            let expected: u8 = rt::known(expected_op)(i, j);
            let _cmp = cmp_eq_impl_u8_u8(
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
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_add8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_add8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_I64AtomicAdd8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                124,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest>,
                    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest,
                >(TestFactoryImpl::<
                    RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest,
                >::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_add8_u_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_and8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_and8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_I64AtomicAnd8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                124,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest>,
                    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest,
                >(TestFactoryImpl::<
                    RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest,
                >::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_and8_u_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_exchange8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_exchange8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicExchange8U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 124)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 124), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 124), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_exchange8_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_or8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_or8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_I64AtomicOr8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                124,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest>,
                    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest,
                >(TestFactoryImpl::<
                    RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest,
                >::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_or8_u_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_sub8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_sub8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_I64AtomicSub8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                124,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest>,
                    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest,
                >(TestFactoryImpl::<
                    RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest,
                >::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_sub8_u_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_xor8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_xor8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_I64AtomicXor8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                124,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest>,
                    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest,
                >(TestFactoryImpl::<
                    RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest,
                >::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_xor8_u_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_add8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicAdd8U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 124)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 124), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 124), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add8_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_and8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_and8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicAnd8U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 124)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 124), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 124), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_and8_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_exchange8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_exchange8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicExchange8U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 124)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 124), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 124), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_exchange8_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_or8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_or8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmTurbofan_I64AtomicOr8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                124,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest>,
                    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest,
                >(TestFactoryImpl::<
                    RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest,
                >::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_or8_u_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_sub8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_sub8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicSub8U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 124)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 124), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 124), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_sub8_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_xor8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_xor8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicXor8U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 124)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 124), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 124), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_xor8_u_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_add8_u(execution_tier: TestExecutionTier) {
    run_u8_bin_op(execution_tier, EXPR_I64_ATOMIC_ADD8_U, Some(add_u8));
}

pub unsafe fn run_wasm_i64_atomic_and8_u(execution_tier: TestExecutionTier) {
    run_u8_bin_op(execution_tier, EXPR_I64_ATOMIC_AND8_U, Some(and_u8));
}

pub unsafe fn run_wasm_i64_atomic_exchange8_u(execution_tier: TestExecutionTier) {
    run_u8_bin_op(execution_tier, EXPR_I64_ATOMIC_EXCHANGE8_U, Some(exchange_u8));
}

pub unsafe fn run_wasm_i64_atomic_or8_u(execution_tier: TestExecutionTier) {
    run_u8_bin_op(execution_tier, EXPR_I64_ATOMIC_OR8_U, Some(or_u8));
}

pub unsafe fn run_wasm_i64_atomic_sub8_u(execution_tier: TestExecutionTier) {
    run_u8_bin_op(execution_tier, EXPR_I64_ATOMIC_SUB8_U, Some(sub_u8));
}

pub unsafe fn run_wasm_i64_atomic_xor8_u(execution_tier: TestExecutionTier) {
    run_u8_bin_op(execution_tier, EXPR_I64_ATOMIC_XOR8_U, Some(xor_u8));
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAdd8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAnd8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchange8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicOr8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicXor8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAdd8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAnd8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchange8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicOr8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicXor8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_compare_exchange(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicCompareExchange".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 127)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 127), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 127), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_compare_exchange(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicCompareExchange".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 127)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 127), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 127), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_compare_exchange(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<usize, usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
        ]),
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
                CommonWasmRunner2::<usize, usize, usize>::call(r as *mut CommonWasmRunner2<usize, usize, usize>, i, j),
                c"initial == r.Call(i, j)"
            );
            let expected = compare_exchange_usize(initial, i, j);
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

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_compare_exchange32_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicCompareExchange32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 147)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 147), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 147), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange32_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange32_u(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicCompareExchange32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 147)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 147), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 147), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange32_u_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_compare_exchange32_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<usize, usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u32>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U as u8,
            element_size_log2_of(MachineRepresentation::Word32) as u8,
            0,
        ]),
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
            let _cmp = cmp_eq_impl_u32(
                initial,
                CommonWasmRunner2::<usize, usize, usize>::call(
                    r as *mut CommonWasmRunner2<usize, usize, usize>,
                    i as usize,
                    j as usize,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"initial == r.Call(i, j)");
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

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_compare_exchange16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE16_U_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicCompareExchange16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 167)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 167), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 167), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange16_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange16_u(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE16_U_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicCompareExchange16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 167)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 167), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 167), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange16_u_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_compare_exchange16_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<usize, usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u16>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U as u8,
            element_size_log2_of(MachineRepresentation::Word16) as u8,
            0,
        ]),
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
            let _cmp = cmp_eq_impl_usize_2(
                initial,
                CommonWasmRunner2::<usize, usize, usize>::call(
                    r as *mut CommonWasmRunner2<usize, usize, usize>,
                    i as usize,
                    j as usize,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"initial == r.Call(i, j)");
            let expected = compare_exchange_u16(initial, i, j);
            let _cmp = cmp_eq_impl_7(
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

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_compare_exchange8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE8_U_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicCompareExchange8U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 187)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 187), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 187), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange8_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_compare_exchange8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE8_U_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicCompareExchange8U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 187)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 187), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 187), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange8_u_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_compare_exchange8_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<usize, usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U as u8,
            element_size_log2_of(MachineRepresentation::Word8) as u8,
            0,
        ]),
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
            let _cmp = cmp_eq_impl_usize_u8(
                initial,
                CommonWasmRunner2::<usize, usize, usize>::call(
                    r as *mut CommonWasmRunner2<usize, usize, usize>,
                    i as usize,
                    j as usize,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"initial == r.Call(i, j)");
            let expected = compare_exchange_u8(initial, i, j);
            let _cmp = cmp_eq_impl_u8_u8(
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

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange8_u_preserves_expected(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE8_U_PRESERVES_EXPECTED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange8_u_preserves_expected_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE8_U_PRESERVES_EXPECTED_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicCompareExchange8UPreservesExpected".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 228)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 228), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 228), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange8_u_preserves_expected_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange8_u_preserves_expected(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE8_U_PRESERVES_EXPECTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange8_u_preserves_expected_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE8_U_PRESERVES_EXPECTED_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicCompareExchange8UPreservesExpected".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 228)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 228), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 228), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange8_u_preserves_expected_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_compare_exchange8_u_preserves_expected(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<usize, usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u8>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U as u8,
            element_size_log2_of(MachineRepresentation::Word8) as u8,
            0,
            EXPR_DROP as u8,
            EXPR_LOCAL_GET as u8,
            0,
        ]),
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i as u8;
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let replacement = j as u8;
            TestingModuleBuilder::write_memory::<u8>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = cmp_eq_impl_usize(
                i,
                CommonWasmRunner2::<usize, usize, usize>::call(r as *mut CommonWasmRunner2<usize, usize, usize>, i, j),
            );
            rt::check!(_cmp, v8_fatal, c"i == r.Call(i, j)");
            let expected = compare_exchange_u8(initial, i as u8, replacement);
            let _cmp = cmp_eq_impl_u8_u8(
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

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE8_U_PRESERVES_EXPECTED_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE8_U_PRESERVES_EXPECTED_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE8_U_PRESERVES_EXPECTED_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTestVtable {
            destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange8UPreservesExpectedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE8_U_PRESERVES_EXPECTED_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTestVtable {
            destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange8UPreservesExpectedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange16_u_preserves_expected(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE16_U_PRESERVES_EXPECTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange16_u_preserves_expected_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE16_U_PRESERVES_EXPECTED_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicCompareExchange16UPreservesExpected".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 229)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 229), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 229), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange16_u_preserves_expected_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange16_u_preserves_expected(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE16_U_PRESERVES_EXPECTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange16_u_preserves_expected_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE16_U_PRESERVES_EXPECTED_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicCompareExchange16UPreservesExpected".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 229)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 229), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 229), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange16_u_preserves_expected_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_compare_exchange16_u_preserves_expected(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<usize, usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u16>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U as u8,
            element_size_log2_of(MachineRepresentation::Word16) as u8,
            0,
            EXPR_DROP as u8,
            EXPR_LOCAL_GET as u8,
            0,
        ]),
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i as u16;
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let replacement = j as u16;
            TestingModuleBuilder::write_memory::<u16>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = cmp_eq_impl_usize(
                i,
                CommonWasmRunner2::<usize, usize, usize>::call(r as *mut CommonWasmRunner2<usize, usize, usize>, i, j),
            );
            rt::check!(_cmp, v8_fatal, c"i == r.Call(i, j)");
            let expected = compare_exchange_u16(initial, i as u16, replacement);
            let _cmp = cmp_eq_impl_7(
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

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE16_U_PRESERVES_EXPECTED_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE16_U_PRESERVES_EXPECTED_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE16_U_PRESERVES_EXPECTED_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTestVtable {
            destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange16UPreservesExpectedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE16_U_PRESERVES_EXPECTED_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTestVtable {
            destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange16UPreservesExpectedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange32_u_preserves_expected(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_PRESERVES_EXPECTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange32_u_preserves_expected_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_PRESERVES_EXPECTED_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicCompareExchange32UPreservesExpected".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 230)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 230), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 230), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange32_u_preserves_expected_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange32_u_preserves_expected(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_PRESERVES_EXPECTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange32_u_preserves_expected_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_PRESERVES_EXPECTED_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicCompareExchange32UPreservesExpected".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 230)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 230), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 230), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange32_u_preserves_expected_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_compare_exchange32_u_preserves_expected(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<usize, usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u32>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U as u8,
            element_size_log2_of(MachineRepresentation::Word32) as u8,
            0,
            EXPR_DROP as u8,
            EXPR_LOCAL_GET as u8,
            0,
        ]),
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let initial = i as u32;
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let replacement = j as u32;
            TestingModuleBuilder::write_memory::<u32>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                initial,
            );
            let _cmp = cmp_eq_impl_usize(
                i,
                CommonWasmRunner2::<usize, usize, usize>::call(r as *mut CommonWasmRunner2<usize, usize, usize>, i, j),
            );
            rt::check!(_cmp, v8_fatal, c"i == r.Call(i, j)");
            let expected = compare_exchange_u32(initial, i as u32, replacement);
            let _cmp = cmp_eq_impl_8(
                expected,
                TestingModuleBuilder::read_memory::<u32>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"expected == r.builder().ReadMemory(&memory[0])");
        }
    }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_PRESERVES_EXPECTED_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_PRESERVES_EXPECTED_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_PRESERVES_EXPECTED_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTestVtable {
            destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UPreservesExpectedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_PRESERVES_EXPECTED_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTestVtable {
            destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UPreservesExpectedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_load(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_load_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_I64AtomicLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                233,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                233,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                233,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest>,
                    UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest,
                >(TestFactoryImpl::<
                    RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest,
                >::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_load_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_load(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_load_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmTurbofan_I64AtomicLoad".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                233,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                233,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                233,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest>,
                    UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest,
                >(TestFactoryImpl::<
                    RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest,
                >::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_load_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_atomic_load(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_LOAD as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
        ]),
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        TestingModuleBuilder::write_memory::<usize>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.add(0),
            expected,
        );
        check_eq_3!(
            expected,
            CommonWasmRunner0::<usize>::call(r as *mut CommonWasmRunner0<usize>),
            c"expected == r.Call()"
        );
    }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_load32_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_load32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicLoad32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 248)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 248), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 248), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_load32_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_load32_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_load32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicLoad32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 248)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 248), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 248), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_load32_u_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_load32_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u32>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_LOAD32_U as u8,
            element_size_log2_of(MachineRepresentation::Word32) as u8,
            0,
        ]),
    );
    let range = ValueHelper::uint32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        TestingModuleBuilder::write_memory::<u32>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.add(0),
            expected,
        );
        let _cmp = cmp_eq_impl_u32(expected, CommonWasmRunner0::<usize>::call(r as *mut CommonWasmRunner0<usize>));
        rt::check!(_cmp, v8_fatal, c"expected == r.Call()");
    }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_load16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_load16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicLoad16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 263)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 263), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 263), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_load16_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_load16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_load16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicLoad16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 263)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 263), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 263), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_load16_u_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_load16_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u16>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_LOAD16_U as u8,
            element_size_log2_of(MachineRepresentation::Word16) as u8,
            0,
        ]),
    );
    let range = ValueHelper::uint16_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        TestingModuleBuilder::write_memory::<u16>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.add(0),
            expected,
        );
        let _cmp = cmp_eq_impl_usize_2(expected, CommonWasmRunner0::<usize>::call(r as *mut CommonWasmRunner0<usize>));
        rt::check!(_cmp, v8_fatal, c"expected == r.Call()");
    }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_load8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_load8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicLoad8U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 278)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 278), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 278), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_load8_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_load8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_load8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicLoad8U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 278)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 278), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 278), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_load8_u_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_load8_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_LOAD8_U as u8,
            element_size_log2_of(MachineRepresentation::Word8) as u8,
            0,
        ]),
    );
    let range = ValueHelper::uint8_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        TestingModuleBuilder::write_memory::<u8>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.add(0),
            expected,
        );
        let _cmp = cmp_eq_impl_usize_u8(expected, CommonWasmRunner0::<usize>::call(r as *mut CommonWasmRunner0<usize>));
        rt::check!(_cmp, v8_fatal, c"expected == r.Call()");
    }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoad8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoad8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_store_load(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_store_load_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicStoreLoad".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 292)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 292), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 292), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_store_load_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_store_load(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_store_load_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicStoreLoad".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 292)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 292), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 292), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_store_load_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_store_load(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_STORE as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_LOAD as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
        ]),
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        check_eq_3!(
            expected,
            CommonWasmRunner::<usize, usize>::call(r as *mut CommonWasmRunner<usize, usize>, i),
            c"expected == r.Call(i)"
        );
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

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_store_load32_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_store_load32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicStoreLoad32U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 311)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 311), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 311), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_store_load32_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_store_load32_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_store_load32_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD32_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmTurbofan_I64AtomicStoreLoad32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                311,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                311,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest>,
                        UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest,
                    >(TestFactoryImpl::<
                        RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest,
                    >::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_store_load32_u_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_atomic_store_load32_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u32>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u32>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_STORE32_U as u8,
            element_size_log2_of(MachineRepresentation::Word32) as u8,
            0,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_LOAD32_U as u8,
            element_size_log2_of(MachineRepresentation::Word32) as u8,
            0,
        ]),
    );
    let range = ValueHelper::uint32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        let _cmp = cmp_eq_impl_u32(
            expected,
            CommonWasmRunner::<usize, usize>::call(r as *mut CommonWasmRunner<usize, usize>, i as usize),
        );
        rt::check!(_cmp, v8_fatal, c"expected == r.Call(i)");
        check_eq_2!(
            expected,
            TestingModuleBuilder::read_memory::<u32>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
            c"expected == r.builder().ReadMemory(&memory[0])"
        );
    }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD32_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_store_load16_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_store_load16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicStoreLoad16U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 330)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 330), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 330), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_store_load16_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_store_load16_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_store_load16_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD16_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmTurbofan_I64AtomicStoreLoad16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                330,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                330,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                330,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest>,
                        UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest,
                    >(TestFactoryImpl::<
                        RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest,
                    >::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_store_load16_u_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_atomic_store_load16_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u16>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_STORE16_U as u8,
            element_size_log2_of(MachineRepresentation::Word16) as u8,
            0,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_LOAD16_U as u8,
            element_size_log2_of(MachineRepresentation::Word16) as u8,
            0,
        ]),
    );
    let range = ValueHelper::uint16_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        let _cmp = cmp_eq_impl_usize_2(
            expected,
            CommonWasmRunner::<usize, usize>::call(r as *mut CommonWasmRunner<usize, usize>, i as usize),
        );
        rt::check!(_cmp, v8_fatal, c"expected == r.Call(i)");
        let _cmp = cmp_eq_impl_7(
            expected,
            TestingModuleBuilder::read_memory::<u16>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        );
        rt::check!(_cmp, v8_fatal, c"expected == r.builder().ReadMemory(&memory[0])");
    }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD16_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_store_load8_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_store_load8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicStoreLoad8U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 349)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 349), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 349), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_store_load8_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_store_load8_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_store_load8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicStoreLoad8U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 349)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 349), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 349), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_store_load8_u_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_store_load8_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems_u8(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        WASM_PAGE_SIZE as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_STORE8_U as u8,
            element_size_log2_of(MachineRepresentation::Word8) as u8,
            0,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_LOAD8_U as u8,
            element_size_log2_of(MachineRepresentation::Word8) as u8,
            0,
        ]),
    );
    let range = ValueHelper::uint8_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = i;
        let _cmp = cmp_eq_impl_usize_u8(
            expected,
            CommonWasmRunner::<usize, usize>::call(r as *mut CommonWasmRunner<usize, usize>, i as usize),
        );
        rt::check!(_cmp, v8_fatal, c"expected == r.Call(i)");
        let _cmp = cmp_eq_impl_u8_u8(
            i,
            TestingModuleBuilder::read_memory::<u8>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        );
        rt::check!(_cmp, v8_fatal, c"i == r.builder().ReadMemory(&memory[0])");
    }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoad8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoad8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Drop tests verify atomic operations are run correctly when the
/// entire 64-bit output is optimized out
pub unsafe fn run_drop_test(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    op: Option<unsafe fn(usize, usize) -> usize>,
) {
    rt::object!(r = WasmRunner::<usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            ATOMIC_PREFIX as u8,
            wasm_op as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_DROP as u8,
            EXPR_LOCAL_GET as u8,
            0,
        ]),
    );
    let initial: usize = 0x1111222233334444;
    let local: usize = 0x1111111111111111;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    check_eq_3!(
        local,
        CommonWasmRunner::<usize, usize>::call(r as *mut CommonWasmRunner<usize, usize>, local),
        c"local == r.Call(local)"
    );
    let expected: usize = rt::known(op)(initial, local);
    check_eq_3!(
        expected,
        TestingModuleBuilder::read_memory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        c"expected == r.builder().ReadMemory(&memory[0])"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_add_drop(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_DROP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_add_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicAddDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 391)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_add_drop_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_and_drop(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND_DROP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_and_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicAndDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 391)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_and_drop_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_exchange_drop(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_DROP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_exchange_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicExchangeDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 391)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_exchange_drop_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_or_drop(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR_DROP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_or_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicOrDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 391)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_or_drop_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_sub_drop(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB_DROP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_sub_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicSubDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 391)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_sub_drop_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_xor_drop(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR_DROP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_xor_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicXorDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 391)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_xor_drop_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_add_drop(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_DROP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicAddDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 391)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add_drop_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_and_drop(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND_DROP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_and_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicAndDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 391)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_and_drop_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_exchange_drop(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_DROP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_exchange_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmTurbofan_I64AtomicExchangeDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                391,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                391,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest>,
                        UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest,
                    >(TestFactoryImpl::<
                        RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest,
                    >::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_exchange_drop_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_or_drop(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR_DROP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_or_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicOrDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 391)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_or_drop_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_sub_drop(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB_DROP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_sub_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicSubDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 391)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_sub_drop_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_xor_drop(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR_DROP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_xor_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicXorDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 391)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 391), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_xor_drop_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_add_drop(execution_tier: TestExecutionTier) {
    run_drop_test(execution_tier, EXPR_I64_ATOMIC_ADD, Some(add_usize));
}

pub unsafe fn run_wasm_i64_atomic_and_drop(execution_tier: TestExecutionTier) {
    run_drop_test(execution_tier, EXPR_I64_ATOMIC_AND, Some(and_usize));
}

pub unsafe fn run_wasm_i64_atomic_exchange_drop(execution_tier: TestExecutionTier) {
    run_drop_test(execution_tier, EXPR_I64_ATOMIC_EXCHANGE, Some(exchange_usize));
}

pub unsafe fn run_wasm_i64_atomic_or_drop(execution_tier: TestExecutionTier) {
    run_drop_test(execution_tier, EXPR_I64_ATOMIC_OR, Some(or_usize));
}

pub unsafe fn run_wasm_i64_atomic_sub_drop(execution_tier: TestExecutionTier) {
    run_drop_test(execution_tier, EXPR_I64_ATOMIC_SUB, Some(sub_usize));
}

pub unsafe fn run_wasm_i64_atomic_xor_drop(execution_tier: TestExecutionTier) {
    run_drop_test(execution_tier, EXPR_I64_ATOMIC_XOR, Some(xor_usize));
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_AND_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAndDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_OR_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicOrDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSubDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_XOR_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicXorDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_AND_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAndDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_OR_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicOrDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSubDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_XOR_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicXorDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_sub16_u_drop(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB16_U_DROP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_sub16_u_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB16_U_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicSub16UDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 394)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 394), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 394), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_sub16_u_drop_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_sub16_u_drop(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB16_U_DROP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_sub16_u_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB16_U_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicSub16UDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 394)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 394), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 394), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_sub16_u_drop_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_sub16_u_drop(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<u16>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_SUB16_U as u8,
            element_size_log2_of(MachineRepresentation::Word16) as u8,
            0,
            EXPR_DROP as u8,
            EXPR_LOCAL_GET as u8,
            0,
        ]),
    );
    let initial: u16 = 7;
    let local: u16 = 0xffe0;
    TestingModuleBuilder::write_memory::<u16>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    let _cmp = cmp_eq_impl_usize_2(
        local,
        CommonWasmRunner::<usize, usize>::call(r as *mut CommonWasmRunner<usize, usize>, local as usize),
    );
    rt::check!(_cmp, v8_fatal, c"local == r.Call(local)");
    let expected = sub_u16(initial, local);
    let _cmp = cmp_eq_impl_7(
        expected,
        TestingModuleBuilder::read_memory::<u16>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
    );
    rt::check!(_cmp, v8_fatal, c"expected == r.builder().ReadMemory(&memory[0])");
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB16_U_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB16_U_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_SUB16_U_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicSub16UDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_SUB16_U_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicSub16UDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange_drop(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_DROP_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicCompareExchangeDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 412)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 412), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 412), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange_drop_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange_drop(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_DROP_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicCompareExchangeDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 412)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 412), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 412), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange_drop_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_compare_exchange_drop(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<usize, usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_DROP as u8,
            EXPR_LOCAL_GET as u8,
            1,
        ]),
    );
    let initial: usize = 0x1111222233334444;
    let local: usize = 0x1111111111111111;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    check_eq_3!(
        local,
        CommonWasmRunner2::<usize, usize, usize>::call(
            r as *mut CommonWasmRunner2<usize, usize, usize>,
            initial,
            local
        ),
        c"local == r.Call(initial, local)"
    );
    let expected = compare_exchange_usize(initial, initial, local);
    check_eq_3!(
        expected,
        TestingModuleBuilder::read_memory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        c"expected == r.builder().ReadMemory(&memory[0])"
    );
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_store_load_drop(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD_DROP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_store_load_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_I64AtomicStoreLoadDrop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                429,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                429,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                429,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest>,
                        UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest,
                    >(TestFactoryImpl::<
                        RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest,
                    >::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_store_load_drop_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_store_load_drop(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD_DROP_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_store_load_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicStoreLoadDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 429)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 429), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 429), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_store_load_drop_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_store_load_drop(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<usize, usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_STORE as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_LOAD as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_DROP as u8,
            EXPR_LOCAL_GET as u8,
            1,
        ]),
    );
    let store_value: usize = 0x1111111111111111;
    let expected: usize = 0xC0DE;
    check_eq_3!(
        expected,
        CommonWasmRunner2::<usize, usize, usize>::call(
            r as *mut CommonWasmRunner2<usize, usize, usize>,
            store_value,
            expected
        ),
        c"expected == r.Call(store_value, expected)"
    );
    check_eq_3!(
        store_value,
        TestingModuleBuilder::read_memory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        c"store_value == r.builder().ReadMemory(&memory[0])"
    );
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_STORE_LOAD_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicStoreLoadDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_STORE_LOAD_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicStoreLoadDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_add_convert_drop(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_CONVERT_DROP_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_add_convert_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_CONVERT_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicAddConvertDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 447)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 447), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 447), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_add_convert_drop_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_add_convert_drop(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_CONVERT_DROP_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add_convert_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_CONVERT_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicAddConvertDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 447)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 447), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 447), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add_convert_drop_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_add_convert_drop(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_ADD as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I32_CONVERT_I64 as u8,
            EXPR_DROP as u8,
            EXPR_LOCAL_GET as u8,
            0,
        ]),
    );
    let initial: usize = 0x1111222233334444;
    let local: usize = 0x1111111111111111;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    check_eq_3!(
        local,
        CommonWasmRunner::<usize, usize>::call(r as *mut CommonWasmRunner<usize, usize>, local),
        c"local == r.Call(local)"
    );
    let expected = add_usize(initial, local);
    check_eq_3!(
        expected,
        TestingModuleBuilder::read_memory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        c"expected == r.builder().ReadMemory(&memory[0])"
    );
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_CONVERT_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_CONVERT_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_CONVERT_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddConvertDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_CONVERT_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddConvertDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_load_convert_drop(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_CONVERT_DROP_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_load_convert_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_CONVERT_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicLoadConvertDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 465)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 465), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 465), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_load_convert_drop_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_load_convert_drop(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_CONVERT_DROP_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_load_convert_drop_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_CONVERT_DROP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicLoadConvertDrop".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 465)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 465), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 465), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_load_convert_drop_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_load_convert_drop(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<u32, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_LOAD as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I32_CONVERT_I64 as u8,
        ]),
    );
    let initial: usize = 0x1111222233334444;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    check_eq_2!(
        initial as u32,
        CommonWasmRunner::<u32, usize>::call(r as *mut CommonWasmRunner<u32, usize>, initial),
        c"static_cast<uint32_t>(initial) == r.Call(initial)"
    );
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_CONVERT_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_CONVERT_DROP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_CONVERT_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadConvertDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_CONVERT_DROP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadConvertDropTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Convert tests verify atomic operations are run correctly when the
/// upper half of the 64-bit output is optimized out
pub unsafe fn run_convert_test(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    op: Option<unsafe fn(usize, usize) -> usize>,
) {
    rt::object!(r = WasmRunner::<u32, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            ATOMIC_PREFIX as u8,
            wasm_op as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I32_CONVERT_I64 as u8,
        ]),
    );
    let initial: usize = 0x1111222233334444;
    let local: usize = 0x1111111111111111;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    check_eq_2!(
        initial as u32,
        CommonWasmRunner::<u32, usize>::call(r as *mut CommonWasmRunner<u32, usize>, local),
        c"static_cast<uint32_t>(initial) == r.Call(local)"
    );
    let expected: usize = rt::known(op)(initial, local);
    check_eq_3!(
        expected,
        TestingModuleBuilder::read_memory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        c"expected == r.builder().ReadMemory(&memory[0])"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_convert_add(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_convert_add_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_ADD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicConvertAdd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 502)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_convert_add_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_convert_and(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_convert_and_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_AND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicConvertAnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 502)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_convert_and_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_convert_exchange(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_EXCHANGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_convert_exchange_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_EXCHANGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicConvertExchange".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 502)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_convert_exchange_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_convert_or(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_convert_or_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_OR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicConvertOr".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 502)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_convert_or_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_convert_sub(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_convert_sub_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_SUB_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicConvertSub".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 502)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_convert_sub_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_convert_xor(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_convert_xor_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_XOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicConvertXor".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 502)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_convert_xor_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_convert_add(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_convert_add_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_ADD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConvertAdd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 502)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_convert_add_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_convert_and(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_convert_and_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_AND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConvertAnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 502)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_convert_and_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_convert_exchange(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_EXCHANGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_convert_exchange_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_EXCHANGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConvertExchange".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 502)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_convert_exchange_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_convert_or(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_convert_or_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_OR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConvertOr".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 502)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_convert_or_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_convert_sub(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_convert_sub_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_SUB_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConvertSub".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 502)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_convert_sub_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_convert_xor(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_convert_xor_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_XOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConvertXor".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 502)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 502), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_convert_xor_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_convert_add(execution_tier: TestExecutionTier) {
    run_convert_test(execution_tier, EXPR_I64_ATOMIC_ADD, Some(add_usize));
}

pub unsafe fn run_wasm_i64_atomic_convert_and(execution_tier: TestExecutionTier) {
    run_convert_test(execution_tier, EXPR_I64_ATOMIC_AND, Some(and_usize));
}

pub unsafe fn run_wasm_i64_atomic_convert_exchange(execution_tier: TestExecutionTier) {
    run_convert_test(execution_tier, EXPR_I64_ATOMIC_EXCHANGE, Some(exchange_usize));
}

pub unsafe fn run_wasm_i64_atomic_convert_or(execution_tier: TestExecutionTier) {
    run_convert_test(execution_tier, EXPR_I64_ATOMIC_OR, Some(or_usize));
}

pub unsafe fn run_wasm_i64_atomic_convert_sub(execution_tier: TestExecutionTier) {
    run_convert_test(execution_tier, EXPR_I64_ATOMIC_SUB, Some(sub_usize));
}

pub unsafe fn run_wasm_i64_atomic_convert_xor(execution_tier: TestExecutionTier) {
    run_convert_test(execution_tier, EXPR_I64_ATOMIC_XOR, Some(xor_usize));
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_EXCHANGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_OR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_SUB_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_XOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_EXCHANGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_OR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_SUB_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_XOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertSubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest),
    pub setup:
        unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertSubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_convert_compare_exchange(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_COMPARE_EXCHANGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_convert_compare_exchange_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_COMPARE_EXCHANGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicConvertCompareExchange".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 505)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 505), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 505), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_convert_compare_exchange_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_convert_compare_exchange(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_COMPARE_EXCHANGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_convert_compare_exchange_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_COMPARE_EXCHANGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConvertCompareExchange".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 505)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 505), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 505), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_convert_compare_exchange_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_convert_compare_exchange(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<u32, usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I32_CONVERT_I64 as u8,
        ]),
    );
    let initial: usize = 0x1111222233334444;
    let local: usize = 0x1111111111111111;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    check_eq_2!(
        initial as u32,
        CommonWasmRunner2::<u32, usize, usize>::call(r as *mut CommonWasmRunner2<u32, usize, usize>, initial, local),
        c"static_cast<uint32_t>(initial) == r.Call(initial, local)"
    );
    let expected = compare_exchange_usize(initial, initial, local);
    check_eq_3!(
        expected,
        TestingModuleBuilder::read_memory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        c"expected == r.builder().ReadMemory(&memory[0])"
    );
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_COMPARE_EXCHANGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_COMPARE_EXCHANGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONVERT_COMPARE_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConvertCompareExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONVERT_COMPARE_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConvertCompareExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// The WASM_I64_EQ operation is used here to test that the index node
/// is lowered correctly.
pub unsafe fn run_non_const_index_test(
    execution_tier: TestExecutionTier,
    wasm_op: WasmOpcode,
    op: Option<unsafe fn(usize, usize) -> usize>,
    rep: MachineRepresentation,
) {
    rt::object!(r = WasmRunner::<u32, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I64_CONST as u8,
            (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((1isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_EQ as u8,
            EXPR_LOCAL_GET as u8,
            0,
            ATOMIC_PREFIX as u8,
            wasm_op as u8,
            element_size_log2_of(rep) as u8,
            0,
            EXPR_I32_CONVERT_I64 as u8,
        ]),
    );
    let initial: usize = 0x1111222233334444;
    let local: usize = 0x5555666677778888;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    check_eq_2!(
        initial as u32,
        CommonWasmRunner::<u32, usize>::call(r as *mut CommonWasmRunner<u32, usize>, local),
        c"static_cast<uint32_t>(initial) == r.Call(local)"
    );
    check_eq_2!(
        rt::known(op)(initial, local) as u32,
        TestingModuleBuilder::read_memory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0))
            as u32,
        c"static_cast<uint32_t>(op(initial, local)) == static_cast<uint32_t>(r.builder().ReadMemory(&memory[0]))"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_const_index_add_narrow(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_ADD_NARROW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_add_narrow_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_ADD_NARROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicConstIndexAddNarrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 548)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_add_narrow_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_const_index_and_narrow(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_AND_NARROW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_and_narrow_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_AND_NARROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicConstIndexAndNarrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 548)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_and_narrow_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_const_index_exchange_narrow(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_EXCHANGE_NARROW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_exchange_narrow_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_EXCHANGE_NARROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicConstIndexExchangeNarrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 548)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_exchange_narrow_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_const_index_or_narrow(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_OR_NARROW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_or_narrow_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_OR_NARROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicConstIndexOrNarrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 548)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_or_narrow_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_const_index_sub_narrow(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_SUB_NARROW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_sub_narrow_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_SUB_NARROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicConstIndexSubNarrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 548)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_sub_narrow_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_const_index_xor_narrow(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_XOR_NARROW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_xor_narrow_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_XOR_NARROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicConstIndexXorNarrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 548)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_xor_narrow_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_const_index_add_narrow(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_ADD_NARROW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_add_narrow_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_ADD_NARROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConstIndexAddNarrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 548)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_add_narrow_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_const_index_and_narrow(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_AND_NARROW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_and_narrow_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_AND_NARROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConstIndexAndNarrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 548)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_and_narrow_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_const_index_exchange_narrow(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_EXCHANGE_NARROW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_exchange_narrow_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_EXCHANGE_NARROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConstIndexExchangeNarrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 548)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_exchange_narrow_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_const_index_or_narrow(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_OR_NARROW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_or_narrow_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_OR_NARROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConstIndexOrNarrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 548)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_or_narrow_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_const_index_sub_narrow(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_SUB_NARROW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_sub_narrow_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_SUB_NARROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConstIndexSubNarrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 548)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_sub_narrow_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_const_index_xor_narrow(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_XOR_NARROW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_xor_narrow_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_XOR_NARROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConstIndexXorNarrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 548)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 548), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_xor_narrow_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_const_index_add_narrow(execution_tier: TestExecutionTier) {
    run_non_const_index_test(execution_tier, EXPR_I64_ATOMIC_ADD32_U, Some(add_usize), MachineRepresentation::Word32);
}

pub unsafe fn run_wasm_i64_atomic_const_index_and_narrow(execution_tier: TestExecutionTier) {
    run_non_const_index_test(execution_tier, EXPR_I64_ATOMIC_AND32_U, Some(and_usize), MachineRepresentation::Word32);
}

pub unsafe fn run_wasm_i64_atomic_const_index_exchange_narrow(execution_tier: TestExecutionTier) {
    run_non_const_index_test(
        execution_tier,
        EXPR_I64_ATOMIC_EXCHANGE32_U,
        Some(exchange_usize),
        MachineRepresentation::Word32,
    );
}

pub unsafe fn run_wasm_i64_atomic_const_index_or_narrow(execution_tier: TestExecutionTier) {
    run_non_const_index_test(execution_tier, EXPR_I64_ATOMIC_OR32_U, Some(or_usize), MachineRepresentation::Word32);
}

pub unsafe fn run_wasm_i64_atomic_const_index_sub_narrow(execution_tier: TestExecutionTier) {
    run_non_const_index_test(execution_tier, EXPR_I64_ATOMIC_SUB32_U, Some(sub_usize), MachineRepresentation::Word32);
}

pub unsafe fn run_wasm_i64_atomic_const_index_xor_narrow(execution_tier: TestExecutionTier) {
    run_non_const_index_test(execution_tier, EXPR_I64_ATOMIC_XOR32_U, Some(xor_usize), MachineRepresentation::Word32);
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_ADD_NARROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_AND_NARROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_EXCHANGE_NARROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_OR_NARROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_SUB_NARROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_XOR_NARROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_ADD_NARROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_AND_NARROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_EXCHANGE_NARROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_OR_NARROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_SUB_NARROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_XOR_NARROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_ADD_NARROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddNarrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_AND_NARROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndNarrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_EXCHANGE_NARROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeNarrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_OR_NARROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrNarrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_SUB_NARROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubNarrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_XOR_NARROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorNarrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_ADD_NARROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddNarrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_AND_NARROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndNarrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_EXCHANGE_NARROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeNarrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_OR_NARROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrNarrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_SUB_NARROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubNarrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_XOR_NARROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorNarrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_const_index_add(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_add_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_ADD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_I64AtomicConstIndexAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                557,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest>,
                        UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest,
                    >(TestFactoryImpl::<
                        RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest,
                    >::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_add_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_const_index_and(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_and_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_AND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_I64AtomicConstIndexAnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                557,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest>,
                        UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest,
                    >(TestFactoryImpl::<
                        RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest,
                    >::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_and_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_const_index_exchange(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_EXCHANGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_exchange_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_EXCHANGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicConstIndexExchange".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 557)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 557), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 557), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_exchange_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_const_index_or(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_or_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_OR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicConstIndexOr".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 557)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 557), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 557), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_or_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_const_index_sub(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_sub_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_SUB_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_I64AtomicConstIndexSub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                557,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest>,
                        UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest,
                    >(TestFactoryImpl::<
                        RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest,
                    >::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_sub_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_const_index_xor(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_xor_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_XOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_I64AtomicConstIndexXor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                557,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest>,
                        UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest,
                    >(TestFactoryImpl::<
                        RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest,
                    >::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_const_index_xor_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_const_index_add(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_ADD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_add_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_ADD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConstIndexAdd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 557)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 557), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 557), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_add_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_const_index_and(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_AND_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_and_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_AND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConstIndexAnd".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 557)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 557), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 557), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_and_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_const_index_exchange(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_EXCHANGE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_exchange_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_EXCHANGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConstIndexExchange".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 557)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 557), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 557), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_exchange_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_const_index_or(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_OR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_or_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_OR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmTurbofan_I64AtomicConstIndexOr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                557,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(),
                557,
            ),
            UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest>,
                        UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest,
                    >(TestFactoryImpl::<
                        RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest,
                    >::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_or_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_const_index_sub(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_SUB_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_sub_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_SUB_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConstIndexSub".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 557)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 557), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 557), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_sub_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_atomic_const_index_xor(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_XOR_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_xor_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_XOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicConstIndexXor".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 557)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 557), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 557), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_const_index_xor_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_const_index_add(execution_tier: TestExecutionTier) {
    run_non_const_index_test(execution_tier, EXPR_I64_ATOMIC_ADD, Some(add_usize), MachineRepresentation::Word64);
}

pub unsafe fn run_wasm_i64_atomic_const_index_and(execution_tier: TestExecutionTier) {
    run_non_const_index_test(execution_tier, EXPR_I64_ATOMIC_AND, Some(and_usize), MachineRepresentation::Word64);
}

pub unsafe fn run_wasm_i64_atomic_const_index_exchange(execution_tier: TestExecutionTier) {
    run_non_const_index_test(
        execution_tier,
        EXPR_I64_ATOMIC_EXCHANGE,
        Some(exchange_usize),
        MachineRepresentation::Word64,
    );
}

pub unsafe fn run_wasm_i64_atomic_const_index_or(execution_tier: TestExecutionTier) {
    run_non_const_index_test(execution_tier, EXPR_I64_ATOMIC_OR, Some(or_usize), MachineRepresentation::Word64);
}

pub unsafe fn run_wasm_i64_atomic_const_index_sub(execution_tier: TestExecutionTier) {
    run_non_const_index_test(execution_tier, EXPR_I64_ATOMIC_SUB, Some(sub_usize), MachineRepresentation::Word64);
}

pub unsafe fn run_wasm_i64_atomic_const_index_xor(execution_tier: TestExecutionTier) {
    run_non_const_index_test(execution_tier, EXPR_I64_ATOMIC_XOR, Some(xor_usize), MachineRepresentation::Word64);
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_EXCHANGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_OR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_SUB_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_XOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_ADD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_AND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_EXCHANGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_OR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_SUB_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_XOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexSubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_CONST_INDEX_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicConstIndexXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexAndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_EXCHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_OR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexOrTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexSubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_CONST_INDEX_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicConstIndexXorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_non_const_index_compare_exchange_narrow(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_NARROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_non_const_index_compare_exchange_narrow_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_NARROW_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicNonConstIndexCompareExchangeNarrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 560)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 560), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 560), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_non_const_index_compare_exchange_narrow_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_non_const_index_compare_exchange_narrow(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_NARROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_non_const_index_compare_exchange_narrow_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_NARROW_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicNonConstIndexCompareExchangeNarrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 560)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 560), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 560), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_non_const_index_compare_exchange_narrow_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_non_const_index_compare_exchange_narrow(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<u32, usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I64_CONST as u8,
            (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((1isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_EQ as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U as u8,
            element_size_log2_of(MachineRepresentation::Word16) as u8,
            0,
            EXPR_I32_CONVERT_I64 as u8,
        ]),
    );
    let initial: usize = 0x4444333322221111;
    let local: usize = 0x9999888877776666;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    let _cmp = cmp_eq_impl_u16(
        initial as u16,
        CommonWasmRunner2::<u32, usize, usize>::call(r as *mut CommonWasmRunner2<u32, usize, usize>, initial, local),
    );
    rt::check!(_cmp, v8_fatal, c"static_cast<uint16_t>(initial) == r.Call(initial, local)");
    let _cmp = cmp_eq_impl_7(
        compare_exchange_usize(initial, initial, local) as u16,
        TestingModuleBuilder::read_memory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0))
            as u16,
    );
    rt::check!(_cmp, v8_fatal, c"static_cast<uint16_t>(CompareExchange(initial, initial, local)) == static_cast<uint16_t>(r.builder().ReadMemory(&memory[0]))");
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_NARROW_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_NARROW_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_NARROW_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTestVtable {
            destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeNarrowTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_NARROW_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTestVtable {
            destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeNarrowTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_non_const_index_compare_exchange(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_non_const_index_compare_exchange_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicNonConstIndexCompareExchange".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 577)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 577), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 577), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_non_const_index_compare_exchange_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_non_const_index_compare_exchange(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_non_const_index_compare_exchange_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicNonConstIndexCompareExchange".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 577)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 577), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 577), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_non_const_index_compare_exchange_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_non_const_index_compare_exchange(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<u32, usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I64_CONST as u8,
            (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((1isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_EQ as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I32_CONVERT_I64 as u8,
        ]),
    );
    let initial: usize = 4444333322221111;
    let local: usize = 0x9999888877776666;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    check_eq_2!(
        initial as u32,
        CommonWasmRunner2::<u32, usize, usize>::call(r as *mut CommonWasmRunner2<u32, usize, usize>, initial, local),
        c"static_cast<uint32_t>(initial) == r.Call(initial, local)"
    );
    check_eq_3!(
        compare_exchange_usize(initial, initial, local),
        TestingModuleBuilder::read_memory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        c"CompareExchange(initial, initial, local) == r.builder().ReadMemory(&memory[0])"
    );
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_TEST_VTABLE: rt::Const<
    (rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexCompareExchangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_NON_CONST_INDEX_COMPARE_EXCHANGE_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTestVtable {
            destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexCompareExchangeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_non_const_index_load8_u(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_NON_CONST_INDEX_LOAD8_U_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_non_const_index_load8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_NON_CONST_INDEX_LOAD8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicNonConstIndexLoad8U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 594)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 594), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 594), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_non_const_index_load8_u_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_non_const_index_load8_u(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_NON_CONST_INDEX_LOAD8_U_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_non_const_index_load8_u_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_NON_CONST_INDEX_LOAD8_U_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicNonConstIndexLoad8U".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 594)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 594), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 594), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_non_const_index_load8_u_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_non_const_index_load8_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I64_CONST as u8,
            (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((1isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_EQ as u8,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_LOAD8_U as u8,
            element_size_log2_of(MachineRepresentation::Word8) as u8,
            0,
            EXPR_I32_CONVERT_I64 as u8,
        ]),
    );
    let expected: usize = 0xffffeeeeddddcccc;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        expected,
    );
    let _cmp =
        logging::cmp_eq_impl_u32(expected as u8, CommonWasmRunner0::<u32>::call(r as *mut CommonWasmRunner0<u32>));
    rt::check!(_cmp, v8_fatal, c"static_cast<uint8_t>(expected) == r.Call()");
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_NON_CONST_INDEX_LOAD8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_NON_CONST_INDEX_LOAD8_U_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_NON_CONST_INDEX_LOAD8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicNonConstIndexLoad8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_NON_CONST_INDEX_LOAD8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicNonConstIndexLoad8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange_fail(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange_fail_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicCompareExchangeFail".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 608)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 608), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 608), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange_fail_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange_fail(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange_fail_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicCompareExchangeFail".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 608)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 608), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 608), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange_fail_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_compare_exchange_fail(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<usize, usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
        ]),
    );
    let initial: usize = 0x1111222233334444;
    let local: usize = 0x1111111111111111;
    let test: usize = 0x2222222222222222;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    check_eq_3!(
        initial,
        CommonWasmRunner2::<usize, usize, usize>::call(r as *mut CommonWasmRunner2<usize, usize, usize>, test, local),
        c"initial == r.Call(test, local)"
    );
    // No memory change on failed compare exchange
    check_eq_3!(
        initial,
        TestingModuleBuilder::read_memory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        c"initial == r.builder().ReadMemory(&memory[0])"
    );
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeFailTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_FAIL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeFailTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange32_u_fail(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_FAIL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange32_u_fail_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_FAIL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicCompareExchange32UFail".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 625)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 625), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 625), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange32_u_fail_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange32_u_fail(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_FAIL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange32_u_fail_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_FAIL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicCompareExchange32UFail".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 625)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 625), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 625), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange32_u_fail_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_compare_exchange32_u_fail(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner2::<usize, usize, usize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U as u8,
            element_size_log2_of(MachineRepresentation::Word32) as u8,
            0,
        ]),
    );
    let initial: usize = 0x1111222233334444;
    let test: usize = 0xffffffff;
    let local: usize = 0xeeeeeeee;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        initial,
    );
    let _cmp = cmp_eq_impl_u32(
        initial as u32,
        CommonWasmRunner2::<usize, usize, usize>::call(r as *mut CommonWasmRunner2<usize, usize, usize>, test, local),
    );
    rt::check!(_cmp, v8_fatal, c"static_cast<uint32_t>(initial) == r.Call(test, local)");
    // No memory change on failed compare exchange
    check_eq_3!(
        initial,
        TestingModuleBuilder::read_memory::<usize>(WasmRunnerBase::builder(r as *mut WasmRunnerBase), memory.add(0)),
        c"initial == r.builder().ReadMemory(&memory[0])"
    );
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_FAIL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_FAIL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_FAIL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UFailTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_FAIL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UFailTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_store_no_considered_effectful(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_atomic_store_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_AtomicStoreNoConsideredEffectful".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 641)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 641), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 641), UniquePtrRunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_atomic_store_no_considered_effectful_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_store_no_considered_effectful(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_atomic_store_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_AtomicStoreNoConsideredEffectful".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 641)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 641), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 641), UniquePtrRunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_atomic_store_no_considered_effectful_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_atomic_store_no_considered_effectful(execution_tier: TestExecutionTier) {
    // Use {Load} instead of {trapping_load}.
    rt::object!(
        scope_wasm_enforce_bounds_checks =
            FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_enforce_bounds_checks, true)
    );
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    TestingModuleBuilder::add_memory_elems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<isize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            load_store_opcode_of(MachineType::Int64(), false) as u8,
            0,
            0,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I64_CONST as u8,
            (20 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((20isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((20isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((20isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((20isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((20isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((20isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((20isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((20isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((20isize >> 63) & ((1 << 7) - 1)) as u8,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_STORE as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I64_EQZ as u8,
        ]),
    );
    let _cmp = cmp_eq_impl_i32_2(1, CommonWasmRunner0::<u32>::call(r as *mut CommonWasmRunner0<u32>));
    rt::check!(_cmp, v8_fatal, c"1 == r.Call()");
}

impl RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffAtomicStoreNoConsideredEffectfulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_STORE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanAtomicStoreNoConsideredEffectfulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_no_effect_test(execution_tier: TestExecutionTier, wasm_op: WasmOpcode) {
    // Use {Load} instead of {trapping_load}.
    rt::object!(
        scope_wasm_enforce_bounds_checks =
            FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_enforce_bounds_checks, true)
    );
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    TestingModuleBuilder::add_memory_elems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<isize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            load_store_opcode_of(MachineType::Int64(), false) as u8,
            0,
            0,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I64_CONST as u8,
            (20 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((20isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((20isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((20isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((20isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((20isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((20isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((20isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((20isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((20isize >> 63) & ((1 << 7) - 1)) as u8,
            ATOMIC_PREFIX as u8,
            wasm_op as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_DROP as u8,
            EXPR_I64_EQZ as u8,
        ]),
    );
    let _cmp = cmp_eq_impl_i32_2(1, CommonWasmRunner0::<u32>::call(r as *mut CommonWasmRunner0<u32>));
    rt::check!(_cmp, v8_fatal, c"1 == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_add_no_considered_effectful(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_atomic_add_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_AtomicAddNoConsideredEffectful".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 667)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 667), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 667), UniquePtrRunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_atomic_add_no_considered_effectful_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_add_no_considered_effectful(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_atomic_add_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_AtomicAddNoConsideredEffectful".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 667)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 667), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 667), UniquePtrRunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_atomic_add_no_considered_effectful_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_atomic_add_no_considered_effectful(execution_tier: TestExecutionTier) {
    run_no_effect_test(execution_tier, EXPR_I64_ATOMIC_ADD);
}

impl RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffAtomicAddNoConsideredEffectfulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_ADD_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanAtomicAddNoConsideredEffectfulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_exchange_no_considered_effectful(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_atomic_exchange_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_AtomicExchangeNoConsideredEffectful".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 671)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 671), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 671), UniquePtrRunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_atomic_exchange_no_considered_effectful_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_exchange_no_considered_effectful(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_atomic_exchange_no_considered_effectful_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_AtomicExchangeNoConsideredEffectful".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 671)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 671), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 671), UniquePtrRunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_atomic_exchange_no_considered_effectful_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_atomic_exchange_no_considered_effectful(execution_tier: TestExecutionTier) {
    run_no_effect_test(execution_tier, EXPR_I64_ATOMIC_EXCHANGE);
}

impl RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffAtomicExchangeNoConsideredEffectfulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanAtomicExchangeNoConsideredEffectfulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_compare_exchange_no_considered_effectful(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_atomic_compare_exchange_no_considered_effectful_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_AtomicCompareExchangeNoConsideredEffectful".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 675)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 675), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 675), UniquePtrRunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_atomic_compare_exchange_no_considered_effectful_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_atomic_compare_exchange_no_considered_effectful(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_atomic_compare_exchange_no_considered_effectful_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_AtomicCompareExchangeNoConsideredEffectful".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 675)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 675), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 675), UniquePtrRunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_atomic_compare_exchange_no_considered_effectful_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_atomic_compare_exchange_no_considered_effectful(execution_tier: TestExecutionTier) {
    // Use {Load} instead of {trapping_load}.
    rt::object!(
        scope_wasm_enforce_bounds_checks =
            FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).wasm_enforce_bounds_checks, true)
    );
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            load_store_opcode_of(MachineType::Int64(), false) as u8,
            0,
            0,
            EXPR_I32_CONST as u8,
            0 & (1u8 << 7).wrapping_sub(1),
            EXPR_I64_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
            (30 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((30isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((30isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((30isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((30isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((30isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((30isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((30isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((30isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((30isize >> 63) & ((1 << 7) - 1)) as u8,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_DROP as u8,
            EXPR_I64_EQZ as u8,
        ]),
    );
    let _cmp = cmp_eq_impl_i32_2(1, CommonWasmRunner0::<u32>::call(r as *mut CommonWasmRunner0<u32>));
    rt::check!(_cmp, v8_fatal, c"1 == r.Call()");
}

impl RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTestVtable {
            destroy: RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmLiftoffAtomicCompareExchangeNoConsideredEffectfulTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_ATOMIC_COMPARE_EXCHANGE_NO_CONSIDERED_EFFECTFUL_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTestVtable {
            destroy: RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmTurbofanAtomicCompareExchangeNoConsideredEffectfulTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_load_use_only_low_word(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_load_use_only_low_word_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicLoadUseOnlyLowWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 689)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 689), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 689), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_load_use_only_low_word_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_load_use_only_low_word(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_load_use_only_low_word_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicLoadUseOnlyLowWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 689)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 689), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 689), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_load_use_only_low_word_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_load_use_only_low_word(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the low word of an I64AtomicLoad.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_LOAD as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I32_CONVERT_I64 as u8,
        ]),
    );
    check_eq_2!(
        0x90abcdef,
        CommonWasmRunner0::<u32>::call(r as *mut CommonWasmRunner0<u32>),
        c"0x90abcdef == r.Call()"
    );
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_USE_ONLY_LOW_WORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_USE_ONLY_LOW_WORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_load_use_only_high_word(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_USE_ONLY_HIGH_WORD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_load_use_only_high_word_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_USE_ONLY_HIGH_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicLoadUseOnlyHighWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 702)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 702), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 702), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_load_use_only_high_word_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_load_use_only_high_word(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_USE_ONLY_HIGH_WORD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_load_use_only_high_word_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_USE_ONLY_HIGH_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicLoadUseOnlyHighWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 702)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 702), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 702), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_load_use_only_high_word_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_load_use_only_high_word(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the high word of an I64AtomicLoad.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_LOAD as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I64_CONST as u8,
            (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((32isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((32isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_ROR as u8,
            EXPR_I32_CONVERT_I64 as u8,
        ]),
    );
    let _cmp = cmp_eq_impl_i32_2(0x12345678, CommonWasmRunner0::<u32>::call(r as *mut CommonWasmRunner0<u32>));
    rt::check!(_cmp, v8_fatal, c"0x12345678 == r.Call()");
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_USE_ONLY_HIGH_WORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_USE_ONLY_HIGH_WORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_LOAD_USE_ONLY_HIGH_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicLoadUseOnlyHighWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_LOAD_USE_ONLY_HIGH_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicLoadUseOnlyHighWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_add_use_only_low_word(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_add_use_only_low_word_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicAddUseOnlyLowWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 717)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 717), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 717), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_add_use_only_low_word_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_add_use_only_low_word(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add_use_only_low_word_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicAddUseOnlyLowWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 717)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 717), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 717), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add_use_only_low_word_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_add_use_only_low_word(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the low word of an I64AtomicLoad.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
            (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((1isize >> 63) & ((1 << 7) - 1)) as u8,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_ADD as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I32_CONVERT_I64 as u8,
        ]),
    );
    check_eq_2!(
        0x90abcdef,
        CommonWasmRunner0::<u32>::call(r as *mut CommonWasmRunner0<u32>),
        c"0x90abcdef == r.Call()"
    );
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_USE_ONLY_LOW_WORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_USE_ONLY_LOW_WORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_add_use_only_high_word(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_USE_ONLY_HIGH_WORD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_add_use_only_high_word_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_USE_ONLY_HIGH_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicAddUseOnlyHighWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 731)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 731), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 731), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_add_use_only_high_word_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_add_use_only_high_word(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_USE_ONLY_HIGH_WORD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add_use_only_high_word_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_USE_ONLY_HIGH_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicAddUseOnlyHighWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 731)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 731), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 731), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_add_use_only_high_word_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_add_use_only_high_word(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the high word of an I64AtomicLoad.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
            (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((1isize >> 63) & ((1 << 7) - 1)) as u8,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_ADD as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I64_CONST as u8,
            (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((32isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((32isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_ROR as u8,
            EXPR_I32_CONVERT_I64 as u8,
        ]),
    );
    let _cmp = cmp_eq_impl_i32_2(0x12345678, CommonWasmRunner0::<u32>::call(r as *mut CommonWasmRunner0<u32>));
    rt::check!(_cmp, v8_fatal, c"0x12345678 == r.Call()");
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_USE_ONLY_HIGH_WORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_USE_ONLY_HIGH_WORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_ADD_USE_ONLY_HIGH_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicAddUseOnlyHighWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_ADD_USE_ONLY_HIGH_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicAddUseOnlyHighWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange_use_only_low_word(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_LOW_WORD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange_use_only_low_word_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyLowWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 746)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 746), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 746), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange_use_only_low_word_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange_use_only_low_word(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_LOW_WORD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange_use_only_low_word_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyLowWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 746)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 746), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 746), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange_use_only_low_word_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_compare_exchange_use_only_low_word(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the low word of an I64AtomicLoad.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
            (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((1isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
            ((*memory.add(1) & ((1i32 << 7) - 1) as usize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            ((*memory.add(1) as isize >> 63) & ((1i32 << 7) - 1) as isize) as u8,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I32_CONVERT_I64 as u8,
        ]),
    );
    check_eq_2!(
        0x90abcdef,
        CommonWasmRunner0::<u32>::call(r as *mut CommonWasmRunner0<u32>),
        c"0x90abcdef == r.Call()"
    );
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_LOW_WORD_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_LOW_WORD_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_LOW_WORD_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTestVtable {
            destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyLowWordTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_LOW_WORD_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTestVtable {
            destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyLowWordTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange_use_only_high_word(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange_use_only_high_word_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicCompareExchangeUseOnlyHighWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 760)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 760), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 760), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange_use_only_high_word_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange_use_only_high_word(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange_use_only_high_word_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicCompareExchangeUseOnlyHighWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 760)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 760), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 760), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange_use_only_high_word_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_compare_exchange_use_only_high_word(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the high word of an I64AtomicLoad.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
            (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((1isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
            ((*memory.add(1) & ((1i32 << 7) - 1) as usize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            (((*memory.add(1) as isize >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
            ((*memory.add(1) as isize >> 63) & ((1i32 << 7) - 1) as isize) as u8,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I64_CONST as u8,
            (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((32isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((32isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_ROR as u8,
            EXPR_I32_CONVERT_I64 as u8,
        ]),
    );
    let _cmp = cmp_eq_impl_i32_2(0x12345678, CommonWasmRunner0::<u32>::call(r as *mut CommonWasmRunner0<u32>));
    rt::check!(_cmp, v8_fatal, c"0x12345678 == r.Call()");
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTestVtable {
            destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchangeUseOnlyHighWordTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTestVtable {
            destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchangeUseOnlyHighWordTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_exchange_use_only_low_word(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_exchange_use_only_low_word_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicExchangeUseOnlyLowWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 776)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 776), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 776), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_exchange_use_only_low_word_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_exchange_use_only_low_word(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_exchange_use_only_low_word_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicExchangeUseOnlyLowWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 776)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 776), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 776), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_exchange_use_only_low_word_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_exchange_use_only_low_word(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the low word of an I64AtomicLoad.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
            (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((1isize >> 63) & ((1 << 7) - 1)) as u8,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_EXCHANGE as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I32_CONVERT_I64 as u8,
        ]),
    );
    check_eq_2!(
        0x90abcdef,
        CommonWasmRunner0::<u32>::call(r as *mut CommonWasmRunner0<u32>),
        c"0x90abcdef == r.Call()"
    );
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_USE_ONLY_LOW_WORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_USE_ONLY_LOW_WORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_exchange_use_only_high_word(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_exchange_use_only_high_word_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicExchangeUseOnlyHighWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 790)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 790), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 790), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_exchange_use_only_high_word_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_exchange_use_only_high_word(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_exchange_use_only_high_word_test_test_info() {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicExchangeUseOnlyHighWord".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 790)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 790), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 790), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_exchange_use_only_high_word_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_exchange_use_only_high_word(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    let initial: usize = 0x1234567890abcdef;
    TestingModuleBuilder::write_memory::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(1),
        initial,
    );
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that we can use just the high word of an I64AtomicLoad.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
            (1 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((1isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((1isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((1isize >> 63) & ((1 << 7) - 1)) as u8,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_EXCHANGE as u8,
            element_size_log2_of(MachineRepresentation::Word64) as u8,
            0,
            EXPR_I64_CONST as u8,
            (32 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((32isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((32isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((32isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_ROR as u8,
            EXPR_I32_CONVERT_I64 as u8,
        ]),
    );
    let _cmp = cmp_eq_impl_i32_2(0x12345678, CommonWasmRunner0::<u32>::call(r as *mut CommonWasmRunner0<u32>));
    rt::check!(_cmp, v8_fatal, c"0x12345678 == r.Call()");
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTestVtable {
        destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicExchangeUseOnlyHighWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_EXCHANGE_USE_ONLY_HIGH_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTestVtable {
        destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest::destroy,
        delete: |p0| unsafe {
            RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicExchangeUseOnlyHighWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange32_u_zero_extended(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_ZERO_EXTENDED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange32_u_zero_extended_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_ZERO_EXTENDED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_I64AtomicCompareExchange32UZeroExtended".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 805)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 805), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 805), UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest>, UniquePtrRunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest>::new_run_wasm_atomics64_test_run_wasm_liftoff_i64_atomic_compare_exchange32_u_zero_extended_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_i64_atomic_compare_exchange32_u_zero_extended(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_ZERO_EXTENDED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange32_u_zero_extended_test_test_info()
 {
    *RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_ZERO_EXTENDED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmAtomics64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_I64AtomicCompareExchange32UZeroExtended".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 805)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 805), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-atomics64-unittest.cc".as_ptr(), 805), UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest>, UniquePtrRunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest>(TestFactoryImpl::<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest>::new_run_wasm_atomics64_test_run_wasm_turbofan_i64_atomic_compare_exchange32_u_zero_extended_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_i64_atomic_compare_exchange32_u_zero_extended(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    *memory.add(1) = 0;
    TestingModuleBuilder::set_memory_shared(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    // Test that the high word of the expected value is cleared in the return
    // value.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((8i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((8i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((8i32 >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0x1234567800000000isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x1234567800000000isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x1234567800000000isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x1234567800000000isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x1234567800000000isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x1234567800000000isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x1234567800000000isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0x1234567800000000isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0x1234567800000000isize >> 63) & ((1 << 7) - 1)) as u8,
            EXPR_I64_CONST as u8,
            (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((0isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
            (((0isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
            ((0isize >> 63) & ((1 << 7) - 1)) as u8,
            ATOMIC_PREFIX as u8,
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U as u8,
            element_size_log2_of(MachineRepresentation::Word32) as u8,
            0,
            EXPR_I64_EQZ as u8,
        ]),
    );
    let _cmp = cmp_eq_impl_i32_2(1, CommonWasmRunner0::<u32>::call(r as *mut CommonWasmRunner0<u32>));
    rt::check!(_cmp, v8_fatal, c"1 == r.Call()");
}

impl RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_ZERO_EXTENDED_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(
            RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_ZERO_EXTENDED_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_LIFTOFF_I64_ATOMIC_COMPARE_EXCHANGE32_U_ZERO_EXTENDED_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTestVtable {
            destroy: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmLiftoffI64AtomicCompareExchange32UZeroExtendedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTestVtable {
    pub destroy: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest),
    pub delete: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest),
    pub set_up: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest),
    pub tear_down: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest),
    pub test_body: unsafe fn(*mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest),
    pub setup: unsafe fn(
        *mut RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_ATOMICS64_TEST_RUN_WASM_TURBOFAN_I64_ATOMIC_COMPARE_EXCHANGE32_U_ZERO_EXTENDED_TEST_VTABLE:
    rt::Const<(rt::VTable<RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTestVtable {
            destroy: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest::destroy,
            delete: |p0| unsafe {
                RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunWasmAtomics64TestRunWasmTurbofanI64AtomicCompareExchange32UZeroExtendedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
