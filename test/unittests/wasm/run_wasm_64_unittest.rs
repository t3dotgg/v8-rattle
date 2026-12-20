// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-64-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::memory::{
    UniquePtrRunWasm64TestRunWasmLiftoffCallI64ParameterTest, UniquePtrRunWasm64TestRunWasmLiftoffCallI64ReturnTest,
    UniquePtrRunWasm64TestRunWasmLiftoffCallInt64SubTest,
    UniquePtrRunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test,
    UniquePtrRunWasm64TestRunWasmLiftoffF32SConvertI64Test, UniquePtrRunWasm64TestRunWasmLiftoffF32UConvertI64Test,
    UniquePtrRunWasm64TestRunWasmLiftoffF64ReinterpretI64Test, UniquePtrRunWasm64TestRunWasmLiftoffF64SConvertI64Test,
    UniquePtrRunWasm64TestRunWasmLiftoffF64UConvertI64Test, UniquePtrRunWasm64TestRunWasmLiftoffI32ConvertI64Test,
    UniquePtrRunWasm64TestRunWasmLiftoffI64AddTest, UniquePtrRunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64AndTest, UniquePtrRunWasm64TestRunWasmLiftoffI64BinopsTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64ClzTest, UniquePtrRunWasm64TestRunWasmLiftoffI64CompareTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64ConstManyTest, UniquePtrRunWasm64TestRunWasmLiftoffI64ConstTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64CtzTest, UniquePtrRunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64DivSTest, UniquePtrRunWasm64TestRunWasmLiftoffI64DivSTrapTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest, UniquePtrRunWasm64TestRunWasmLiftoffI64DivUTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64DivUTrapTest, UniquePtrRunWasm64TestRunWasmLiftoffI64EqTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64EqzTest, UniquePtrRunWasm64TestRunWasmLiftoffI64GeSTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64GeUTest, UniquePtrRunWasm64TestRunWasmLiftoffI64GlobalTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64GtSTest, UniquePtrRunWasm64TestRunWasmLiftoffI64GtUTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64IorTest, UniquePtrRunWasm64TestRunWasmLiftoffI64LeSTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64LeUTest, UniquePtrRunWasm64TestRunWasmLiftoffI64LtSTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64LtUTest, UniquePtrRunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64MulWideSTest, UniquePtrRunWasm64TestRunWasmLiftoffI64MulWideUTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64NeTest, UniquePtrRunWasm64TestRunWasmLiftoffI64Popcnt2Test,
    UniquePtrRunWasm64TestRunWasmLiftoffI64PopcntTest, UniquePtrRunWasm64TestRunWasmLiftoffI64ReinterpretF64Test,
    UniquePtrRunWasm64TestRunWasmLiftoffI64RemSTest, UniquePtrRunWasm64TestRunWasmLiftoffI64RemSTrapTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64RemUTest, UniquePtrRunWasm64TestRunWasmLiftoffI64RemUTrapTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64RolTest, UniquePtrRunWasm64TestRunWasmLiftoffI64RorTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64SConvertF32Test, UniquePtrRunWasm64TestRunWasmLiftoffI64SConvertF64Test,
    UniquePtrRunWasm64TestRunWasmLiftoffI64SConvertI32Test, UniquePtrRunWasm64TestRunWasmLiftoffI64SConvertSatF32Test,
    UniquePtrRunWasm64TestRunWasmLiftoffI64SConvertSatF64Test,
    UniquePtrRunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest, UniquePtrRunWasm64TestRunWasmLiftoffI64ShlTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest, UniquePtrRunWasm64TestRunWasmLiftoffI64ShrSTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64ShrUTest, UniquePtrRunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64SubTest, UniquePtrRunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64UConvertF32Test, UniquePtrRunWasm64TestRunWasmLiftoffI64UConvertF64Test,
    UniquePtrRunWasm64TestRunWasmLiftoffI64UConvertI32Test, UniquePtrRunWasm64TestRunWasmLiftoffI64UConvertSatF32Test,
    UniquePtrRunWasm64TestRunWasmLiftoffI64UConvertSatF64Test, UniquePtrRunWasm64TestRunWasmLiftoffI64WasmRunnerTest,
    UniquePtrRunWasm64TestRunWasmLiftoffI64XorTest, UniquePtrRunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest,
    UniquePtrRunWasm64TestRunWasmLiftoffLoadMemI64Test, UniquePtrRunWasm64TestRunWasmLiftoffLoadStoreI64SxTest,
    UniquePtrRunWasm64TestRunWasmLiftoffMemI64SumTest, UniquePtrRunWasm64TestRunWasmLiftoffMixedCallI64_0Test,
    UniquePtrRunWasm64TestRunWasmLiftoffMixedCallI64_1Test, UniquePtrRunWasm64TestRunWasmLiftoffMixedCallI64_2Test,
    UniquePtrRunWasm64TestRunWasmLiftoffMixedCallI64_3Test, UniquePtrRunWasm64TestRunWasmLiftoffRegress5800AddTest,
    UniquePtrRunWasm64TestRunWasmLiftoffRegress5800SubTest, UniquePtrRunWasm64TestRunWasmLiftoffRegress5874Test,
    UniquePtrRunWasm64TestRunWasmLiftoffRegression6858Test, UniquePtrRunWasm64TestRunWasmLiftoffReturnI64Test,
    UniquePtrRunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test,
    UniquePtrRunWasm64TestRunWasmLiftoffStoreI64NarrowedTest,
    UniquePtrRunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest,
    UniquePtrRunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test,
    UniquePtrRunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest,
    UniquePtrRunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest,
    UniquePtrRunWasm64TestRunWasmTurbofanCallI64ParameterTest, UniquePtrRunWasm64TestRunWasmTurbofanCallI64ReturnTest,
    UniquePtrRunWasm64TestRunWasmTurbofanCallInt64SubTest,
    UniquePtrRunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test,
    UniquePtrRunWasm64TestRunWasmTurbofanF32SConvertI64Test, UniquePtrRunWasm64TestRunWasmTurbofanF32UConvertI64Test,
    UniquePtrRunWasm64TestRunWasmTurbofanF64ReinterpretI64Test,
    UniquePtrRunWasm64TestRunWasmTurbofanF64SConvertI64Test, UniquePtrRunWasm64TestRunWasmTurbofanF64UConvertI64Test,
    UniquePtrRunWasm64TestRunWasmTurbofanI32ConvertI64Test, UniquePtrRunWasm64TestRunWasmTurbofanI64AddTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest, UniquePtrRunWasm64TestRunWasmTurbofanI64AndTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64BinopsTest, UniquePtrRunWasm64TestRunWasmTurbofanI64ClzTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64CompareTest, UniquePtrRunWasm64TestRunWasmTurbofanI64ConstManyTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64ConstTest, UniquePtrRunWasm64TestRunWasmTurbofanI64CtzTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest, UniquePtrRunWasm64TestRunWasmTurbofanI64DivSTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64DivSTrapTest, UniquePtrRunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64DivUTest, UniquePtrRunWasm64TestRunWasmTurbofanI64DivUTrapTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64EqTest, UniquePtrRunWasm64TestRunWasmTurbofanI64EqzTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64GeSTest, UniquePtrRunWasm64TestRunWasmTurbofanI64GeUTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64GlobalTest, UniquePtrRunWasm64TestRunWasmTurbofanI64GtSTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64GtUTest, UniquePtrRunWasm64TestRunWasmTurbofanI64IorTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64LeSTest, UniquePtrRunWasm64TestRunWasmTurbofanI64LeUTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64LtSTest, UniquePtrRunWasm64TestRunWasmTurbofanI64LtUTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64MulWideSTest, UniquePtrRunWasm64TestRunWasmTurbofanI64MulWideUTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64NeTest, UniquePtrRunWasm64TestRunWasmTurbofanI64Popcnt2Test,
    UniquePtrRunWasm64TestRunWasmTurbofanI64PopcntTest, UniquePtrRunWasm64TestRunWasmTurbofanI64ReinterpretF64Test,
    UniquePtrRunWasm64TestRunWasmTurbofanI64RemSTest, UniquePtrRunWasm64TestRunWasmTurbofanI64RemSTrapTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64RemUTest, UniquePtrRunWasm64TestRunWasmTurbofanI64RemUTrapTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64RolTest, UniquePtrRunWasm64TestRunWasmTurbofanI64RorTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64SConvertF32Test, UniquePtrRunWasm64TestRunWasmTurbofanI64SConvertF64Test,
    UniquePtrRunWasm64TestRunWasmTurbofanI64SConvertI32Test,
    UniquePtrRunWasm64TestRunWasmTurbofanI64SConvertSatF32Test,
    UniquePtrRunWasm64TestRunWasmTurbofanI64SConvertSatF64Test,
    UniquePtrRunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest, UniquePtrRunWasm64TestRunWasmTurbofanI64ShlTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest, UniquePtrRunWasm64TestRunWasmTurbofanI64ShrSTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64ShrUTest, UniquePtrRunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64SubTest, UniquePtrRunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64UConvertF32Test, UniquePtrRunWasm64TestRunWasmTurbofanI64UConvertF64Test,
    UniquePtrRunWasm64TestRunWasmTurbofanI64UConvertI32Test,
    UniquePtrRunWasm64TestRunWasmTurbofanI64UConvertSatF32Test,
    UniquePtrRunWasm64TestRunWasmTurbofanI64UConvertSatF64Test, UniquePtrRunWasm64TestRunWasmTurbofanI64WasmRunnerTest,
    UniquePtrRunWasm64TestRunWasmTurbofanI64XorTest, UniquePtrRunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest,
    UniquePtrRunWasm64TestRunWasmTurbofanLoadMemI64Test, UniquePtrRunWasm64TestRunWasmTurbofanLoadStoreI64SxTest,
    UniquePtrRunWasm64TestRunWasmTurbofanMemI64SumTest, UniquePtrRunWasm64TestRunWasmTurbofanMixedCallI64_0Test,
    UniquePtrRunWasm64TestRunWasmTurbofanMixedCallI64_1Test, UniquePtrRunWasm64TestRunWasmTurbofanMixedCallI64_2Test,
    UniquePtrRunWasm64TestRunWasmTurbofanMixedCallI64_3Test, UniquePtrRunWasm64TestRunWasmTurbofanRegress5800AddTest,
    UniquePtrRunWasm64TestRunWasmTurbofanRegress5800SubTest, UniquePtrRunWasm64TestRunWasmTurbofanRegress5874Test,
    UniquePtrRunWasm64TestRunWasmTurbofanRegression6858Test, UniquePtrRunWasm64TestRunWasmTurbofanReturnI64Test,
    UniquePtrRunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test,
    UniquePtrRunWasm64TestRunWasmTurbofanStoreI64NarrowedTest,
    UniquePtrRunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest,
    UniquePtrRunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test,
    UniquePtrRunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest,
    UniquePtrRunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest, allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::lib::vector::VectorWasmType;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging;
use crate::src::base::bits::{rotate_left64, rotate_right64, signed_mul_high64, unsigned_mul_high64};
use crate::src::base::logging::{check_eq, check_eq_3, cmp_eq_impl_2, cmp_eq_impl_3, cmp_eq_impl_i32_usize, v8_fatal};
use crate::src::base::macros::{arraysize, bit_cast};
use crate::src::base::numerics::safe_conversions::{IS_SUPPORTED, IsValueInRangeFastOp, is_value_in_range_for_numeric_type};
use crate::src::base::numerics::safe_conversions_impl::DstRangeRelationToSrcRangeImpl;
use crate::src::base::overflowing_math::{
    add_with_wraparound_isize, mul_with_wraparound_isize, shl_with_wraparound_isize, sub_with_wraparound_isize,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::vector_of;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::codegen::signature::{Signature, SignatureBuilderFunctionSig};
use crate::src::copies::base::logging::{cmp_eq_impl_i32, cmp_eq_impl_isize_i32, cmp_eq_impl_isize_isize};
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::wasm::value_type::{ValueType, WASM_FUNC_REF, WASM_I32, WASM_I64, WASM_VOID};
use crate::src::wasm::wasm_constants::{VOID_CODE, WASM_PAGE_SIZE};
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::{
    EXPR_BLOCK, EXPR_BR, EXPR_BR_IF, EXPR_CALL_FUNCTION, EXPR_CALL_INDIRECT, EXPR_DROP, EXPR_END,
    EXPR_F32_S_CONVERT_I64, EXPR_F32_U_CONVERT_I64, EXPR_F64_CONST, EXPR_F64_REINTERPRET_I64, EXPR_F64_S_CONVERT_I64,
    EXPR_F64_U_CONVERT_I64, EXPR_GLOBAL_GET, EXPR_GLOBAL_SET, EXPR_I32_CONST, EXPR_I32_CONVERT_I64, EXPR_I32_SUB,
    EXPR_I64_ADD, EXPR_I64_AND, EXPR_I64_CLZ, EXPR_I64_CONST, EXPR_I64_CTZ, EXPR_I64_DIV_S, EXPR_I64_DIV_U,
    EXPR_I64_EQ, EXPR_I64_EQZ, EXPR_I64_GE_S, EXPR_I64_GE_U, EXPR_I64_GT_S, EXPR_I64_GT_U, EXPR_I64_IOR, EXPR_I64_LE_S,
    EXPR_I64_LE_U, EXPR_I64_LOAD_MEM, EXPR_I64_LOAD_MEM16_S, EXPR_I64_LOAD_MEM32_S, EXPR_I64_LOAD_MEM8_S,
    EXPR_I64_LT_S, EXPR_I64_LT_U, EXPR_I64_MUL, EXPR_I64_MUL_WIDE_S, EXPR_I64_MUL_WIDE_U, EXPR_I64_NE, EXPR_I64_POPCNT,
    EXPR_I64_REINTERPRET_F64, EXPR_I64_REM_S, EXPR_I64_REM_U, EXPR_I64_ROL, EXPR_I64_ROR, EXPR_I64_SHL, EXPR_I64_SHR_S,
    EXPR_I64_SHR_U, EXPR_I64_STORE_MEM, EXPR_I64_STORE_MEM16, EXPR_I64_STORE_MEM32, EXPR_I64_STORE_MEM8, EXPR_I64_SUB,
    EXPR_I64_S_CONVERT_F32, EXPR_I64_S_CONVERT_F64, EXPR_I64_S_CONVERT_I32, EXPR_I64_S_CONVERT_SAT_F32,
    EXPR_I64_S_CONVERT_SAT_F64, EXPR_I64_U_CONVERT_F32, EXPR_I64_U_CONVERT_F64, EXPR_I64_U_CONVERT_I32,
    EXPR_I64_U_CONVERT_SAT_F32, EXPR_I64_U_CONVERT_SAT_F64, EXPR_I64_XOR, EXPR_IF, EXPR_LOCAL_GET, EXPR_LOCAL_SET,
    EXPR_LOOP, EXPR_RETURN, NUMERIC_PREFIX, WasmOpcode,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::copies::src::base::logging::{cmp_eq_impl_f32, cmp_eq_impl_f64};
use crate::test_::common::value_helper::{ValueHelper, check_double_eq, check_float_eq};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::load_store_opcode_of;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner, CommonWasmRunnerI32I32_2, CommonWasmRunnerIsizeI32, CommonWasmRunnerIsizeIsize,
    CommonWasmRunnerIsizeIsizeIsize, CommonWasmRunnerIsizeIsizeIsize_2, CommonWasmRunnerUsizeUsize, CommonWasmRunner_3,
    TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase, add_code, check_trap64,
    check_trap64_2, test_execution_tier,
};
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_i32_2;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_isize_i64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{
    WasmExecutionTestBase, WasmRunner, WasmRunnerI32I32_2, WasmRunnerIsizeI32, WasmRunnerIsizeIsize,
    WasmRunnerIsizeIsizeIsize, WasmRunnerIsizeIsizeIsize_2, WasmRunnerUsizeUsize, WasmRunner_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ConstTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64ConstTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_const(test_execution_tier::LIFTOFF); }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64ConstTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Const".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                27,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64ConstTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64ConstTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64ConstTest>::new_run_wasm64_test_run_wasm_liftoff_i64_const_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ConstTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64ConstTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_const(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CONST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_const_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CONST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64ConstTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Const".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                27,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64ConstTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64ConstTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64ConstTest>::new_run_wasm64_test_run_wasm_turbofan_i64_const_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_const(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<isize>::construct(execution_tier));
    let expected_value: isize = 0x1122334455667788;
    // return(kExpectedValue)
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I64_CONST as u8,
                ((expected_value & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((expected_value >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((expected_value >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((expected_value >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((expected_value >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((expected_value >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((expected_value >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                (((expected_value >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                ((expected_value >> 56) & ((1i32 << 7) - 1) as isize) as u8,
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    let _cmp =
        cmp_eq_impl_isize_isize(expected_value, CommonWasmRunner_3::<isize>::call(r as *mut CommonWasmRunner_3<isize>));
    rt::check!(_cmp, v8_fatal, c"kExpectedValue == r.Call()");
}

impl RunWasm64TestRunWasmLiftoffI64ConstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_CONST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64ConstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CONST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ConstTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ConstTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ConstTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ConstTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ConstTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ConstTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ConstTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_CONST_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64ConstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64ConstTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64ConstTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64ConstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64ConstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ConstTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ConstTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ConstTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ConstTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ConstTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ConstTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ConstTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CONST_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64ConstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64ConstTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64ConstTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64ConstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64ConstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ConstManyTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64ConstManyTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_const_many(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_CONST_MANY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_const_many_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_CONST_MANY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64ConstManyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Const_many".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64ConstManyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64ConstManyTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64ConstManyTest>::new_run_wasm64_test_run_wasm_liftoff_i64_const_many_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ConstManyTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64ConstManyTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_const_many(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CONST_MANY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_const_many_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CONST_MANY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64ConstManyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Const_many".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64ConstManyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64ConstManyTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64ConstManyTest>::new_run_wasm64_test_run_wasm_turbofan_i64_const_many_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_const_many(execution_tier: TestExecutionTier) {
    let mut cntr: i32 = 0;
    let range = ValueHelper::uint32_vector();
    for i in rt::values(range.begin(), range.end()) {
        rt::object!(r = WasmRunner_2::<isize>::construct(execution_tier));
        let expected_value = ((i as isize) << 32) | cntr as isize;
        // return(kExpectedValue)
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I64_CONST as u8,
                    ((expected_value & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((expected_value >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((expected_value >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((expected_value >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((expected_value >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((expected_value >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((expected_value >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((expected_value >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((expected_value >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    ((expected_value >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                ] as *const [u8; 11] as *const u8,
                __size: 11,
            },
        );
        let _cmp = cmp_eq_impl_isize_isize(
            expected_value,
            CommonWasmRunner_3::<isize>::call(r as *mut CommonWasmRunner_3<isize>),
        );
        rt::check!(_cmp, v8_fatal, c"kExpectedValue == r.Call()");
        cntr = cntr.wrapping_add(1);
    }
}

impl RunWasm64TestRunWasmLiftoffI64ConstManyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_CONST_MANY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64ConstManyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CONST_MANY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ConstManyTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ConstManyTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ConstManyTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ConstManyTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ConstManyTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ConstManyTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ConstManyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_CONST_MANY_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64ConstManyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64ConstManyTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64ConstManyTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64ConstManyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64ConstManyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ConstManyTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ConstManyTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ConstManyTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ConstManyTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ConstManyTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ConstManyTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ConstManyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CONST_MANY_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64ConstManyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64ConstManyTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64ConstManyTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64ConstManyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64ConstManyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffReturnI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffReturnI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_return_i64(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_RETURN_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_return_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_RETURN_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffReturnI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Return_I64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                47,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffReturnI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffReturnI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffReturnI64Test>::new_run_wasm64_test_run_wasm_liftoff_return_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanReturnI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanReturnI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_return_i64(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_RETURN_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_return_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_RETURN_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanReturnI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Return_I64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                47,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanReturnI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanReturnI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanReturnI64Test>::new_run_wasm64_test_run_wasm_turbofan_return_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_return_i64(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<isize, isize>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_RETURN as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let _cmp = cmp_eq_impl_isize_isize(
            i,
            CommonWasmRunner::<isize, isize>::call_4(r as *mut CommonWasmRunner<isize, isize>, i),
        );
        rt::check!(_cmp, v8_fatal, c"i == r.Call(i)");
    }
}

impl RunWasm64TestRunWasmLiftoffReturnI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_RETURN_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanReturnI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_RETURN_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffReturnI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffReturnI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffReturnI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffReturnI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffReturnI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffReturnI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffReturnI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_RETURN_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffReturnI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffReturnI64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffReturnI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffReturnI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffReturnI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanReturnI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanReturnI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanReturnI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanReturnI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanReturnI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanReturnI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanReturnI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_RETURN_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanReturnI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanReturnI64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanReturnI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanReturnI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanReturnI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64AddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64AddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_add(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_add_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64AddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                55,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64AddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64AddTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64AddTest>::new_run_wasm64_test_run_wasm_liftoff_i64_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64AddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64AddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_add(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_add_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64AddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                55,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64AddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64AddTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64AddTest>::new_run_wasm64_test_run_wasm_turbofan_i64_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_add(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_ADD as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = cmp_eq_impl_isize_isize(
                add_with_wraparound_isize(i, j),
                CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i, j),
            );
            rt::check!(_cmp, v8_fatal, c"base::AddWithWraparound(i, j) == r.Call(i, j)");
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64AddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64AddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64AddTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AddTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AddTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AddTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AddTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AddTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64AddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64AddTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64AddTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64AddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64AddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64AddTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AddTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AddTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AddTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AddTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AddTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64AddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64AddTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64AddTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64AddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64AddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// The i64 add and subtract regression tests need a 64-bit value with a non-zero
/// upper half. This upper half was clobbering eax, leading to the function
/// returning 1 rather than 0.
pub const HAS_BIT33_ON: isize = 0x100000000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffRegress5800AddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffRegress5800AddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_regress5800_add(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESS5800_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_regress5800_add_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESS5800_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffRegress5800AddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Regress5800_Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                70,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffRegress5800AddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffRegress5800AddTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffRegress5800AddTest>::new_run_wasm64_test_run_wasm_liftoff_regress5800_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanRegress5800AddTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanRegress5800AddTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_regress5800_add(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESS5800_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_regress5800_add_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESS5800_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanRegress5800AddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Regress5800_Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                70,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanRegress5800AddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanRegress5800AddTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanRegress5800AddTest>::new_run_wasm64_test_run_wasm_turbofan_regress5800_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_regress5800_add(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_BLOCK as u8,
                VOID_CODE,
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
                ((HAS_BIT33_ON & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((HAS_BIT33_ON >> 63) & ((1 << 7) - 1)) as u8,
                EXPR_I64_ADD as u8,
                EXPR_I64_EQZ as u8,
                EXPR_BR_IF as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 42] as *const u8,
            __size: 42,
        },
    );
    check_eq!(0, CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>), c"0 == r.Call()");
}

impl RunWasm64TestRunWasmLiftoffRegress5800AddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESS5800_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanRegress5800AddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESS5800_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffRegress5800AddTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5800AddTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5800AddTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5800AddTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5800AddTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5800AddTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5800AddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESS5800_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffRegress5800AddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffRegress5800AddTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffRegress5800AddTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffRegress5800AddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffRegress5800AddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanRegress5800AddTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5800AddTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5800AddTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5800AddTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5800AddTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5800AddTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5800AddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESS5800_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanRegress5800AddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanRegress5800AddTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanRegress5800AddTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanRegress5800AddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanRegress5800AddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64SubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_sub(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_sub_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64SubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Sub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                79,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64SubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64SubTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64SubTest>::new_run_wasm64_test_run_wasm_liftoff_i64_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64SubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_sub(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_sub_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64SubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Sub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                79,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64SubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64SubTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64SubTest>::new_run_wasm64_test_run_wasm_turbofan_i64_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_sub(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_SUB as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = cmp_eq_impl_isize_isize(
                sub_with_wraparound_isize(i, j),
                CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i, j),
            );
            rt::check!(_cmp, v8_fatal, c"base::SubWithWraparound(i, j) == r.Call(i, j)");
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64SubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SUB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64SubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SUB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SubTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SubTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SubTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SubTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SubTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SubTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64SubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64SubTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64SubTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64SubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64SubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SubTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SubTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SubTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SubTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SubTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SubTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64SubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64SubTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64SubTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64SubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64SubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffRegress5800SubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffRegress5800SubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_regress5800_sub(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESS5800_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_regress5800_sub_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESS5800_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffRegress5800SubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Regress5800_Sub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffRegress5800SubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffRegress5800SubTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffRegress5800SubTest>::new_run_wasm64_test_run_wasm_liftoff_regress5800_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanRegress5800SubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanRegress5800SubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_regress5800_sub(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESS5800_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_regress5800_sub_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESS5800_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanRegress5800SubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Regress5800_Sub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanRegress5800SubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanRegress5800SubTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanRegress5800SubTest>::new_run_wasm64_test_run_wasm_turbofan_regress5800_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_regress5800_sub(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_BLOCK as u8,
                VOID_CODE,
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
                ((HAS_BIT33_ON & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((HAS_BIT33_ON >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((HAS_BIT33_ON >> 63) & ((1 << 7) - 1)) as u8,
                EXPR_I64_SUB as u8,
                EXPR_I64_EQZ as u8,
                EXPR_BR_IF as u8,
                0u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_RETURN as u8,
                EXPR_END as u8,
                EXPR_I32_CONST as u8,
                (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0i32 >> 28) & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 42] as *const u8,
            __size: 42,
        },
    );
    check_eq!(0, CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>), c"0 == r.Call()");
}

impl RunWasm64TestRunWasmLiftoffRegress5800SubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESS5800_SUB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanRegress5800SubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESS5800_SUB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffRegress5800SubTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5800SubTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5800SubTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5800SubTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5800SubTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5800SubTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5800SubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESS5800_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffRegress5800SubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffRegress5800SubTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffRegress5800SubTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffRegress5800SubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffRegress5800SubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanRegress5800SubTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5800SubTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5800SubTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5800SubTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5800SubTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5800SubTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5800SubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESS5800_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanRegress5800SubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanRegress5800SubTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanRegress5800SubTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanRegress5800SubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanRegress5800SubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_add_use_only_low_word(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ADD_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_add_use_only_low_word_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ADD_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64AddUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                98,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest>::new_run_wasm64_test_run_wasm_liftoff_i64_add_use_only_low_word_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_add_use_only_low_word(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ADD_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_add_use_only_low_word_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ADD_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64AddUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                98,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest>::new_run_wasm64_test_run_wasm_turbofan_i64_add_use_only_low_word_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_add_use_only_low_word(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_ADD as u8, EXPR_I32_CONVERT_I64 as u8]
                as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            check_eq!(
                add_with_wraparound_isize(i, j) as i32,
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i, j),
                c"static_cast<int32_t>(base::AddWithWraparound(i, j)) == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ADD_USE_ONLY_LOW_WORD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ADD_USE_ONLY_LOW_WORD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ADD_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64AddUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ADD_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64AddUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_sub_use_only_low_word(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SUB_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_sub_use_only_low_word_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SUB_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64SubUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    110,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                110,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest>::new_run_wasm64_test_run_wasm_liftoff_i64_sub_use_only_low_word_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_sub_use_only_low_word(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SUB_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_sub_use_only_low_word_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SUB_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64SubUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    110,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                110,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest>::new_run_wasm64_test_run_wasm_turbofan_i64_sub_use_only_low_word_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_sub_use_only_low_word(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_SUB as u8, EXPR_I32_CONVERT_I64 as u8]
                as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            check_eq!(
                sub_with_wraparound_isize(i, j) as i32,
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i, j),
                c"static_cast<int32_t>(base::SubWithWraparound(i, j)) == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SUB_USE_ONLY_LOW_WORD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SUB_USE_ONLY_LOW_WORD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SUB_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64SubUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SUB_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64SubUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_mul_use_only_low_word(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_MUL_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_mul_use_only_low_word_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_MUL_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64MulUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                122,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest>::new_run_wasm64_test_run_wasm_liftoff_i64_mul_use_only_low_word_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_mul_use_only_low_word(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_MUL_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_mul_use_only_low_word_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_MUL_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64MulUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                122,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest>::new_run_wasm64_test_run_wasm_turbofan_i64_mul_use_only_low_word_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_mul_use_only_low_word(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_MUL as u8, EXPR_I32_CONVERT_I64 as u8]
                as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            check_eq!(
                mul_with_wraparound_isize(i, j) as i32,
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i, j),
                c"static_cast<int32_t>(base::MulWithWraparound(i, j)) == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_MUL_USE_ONLY_LOW_WORD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_MUL_USE_ONLY_LOW_WORD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_MUL_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64MulUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_MUL_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64MulUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64MulWideSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64MulWideSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_mul_wide_s(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_MUL_WIDE_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_mul_wide_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_MUL_WIDE_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64MulWideSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64MulWideS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                135,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64MulWideSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64MulWideSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64MulWideSTest>::new_run_wasm64_test_run_wasm_liftoff_i64_mul_wide_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64MulWideSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64MulWideSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_mul_wide_s(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_MUL_WIDE_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_mul_wide_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_MUL_WIDE_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64MulWideSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64MulWideS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                135,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64MulWideSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64MulWideSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64MulWideSTest>::new_run_wasm64_test_run_wasm_turbofan_i64_mul_wide_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_mul_wide_s(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_wide_arithmetic, true);
    rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
    let global =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_I64.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                1,
                NUMERIC_PREFIX as u8,
                EXPR_I64_MUL_WIDE_S as u8,
                EXPR_GLOBAL_SET as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size: 8,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected_low = mul_with_wraparound_isize(i, j);
            let expected_high = signed_mul_high64(i, j);
            let actual_low = CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i, j);
            let actual_high = WasmValue::to_i64(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                global,
            ));
            let _cmp = cmp_eq_impl_isize_isize(expected_low, actual_low);
            rt::check!(_cmp, v8_fatal, c"expected_low == actual_low");
            let _cmp = cmp_eq_impl_isize_isize(expected_high, actual_high);
            rt::check!(_cmp, v8_fatal, c"expected_high == actual_high");
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64MulWideSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_MUL_WIDE_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64MulWideSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_MUL_WIDE_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64MulWideSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulWideSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulWideSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulWideSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulWideSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulWideSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulWideSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_MUL_WIDE_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64MulWideSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64MulWideSTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64MulWideSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64MulWideSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64MulWideSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64MulWideSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulWideSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulWideSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulWideSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulWideSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulWideSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulWideSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_MUL_WIDE_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64MulWideSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64MulWideSTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64MulWideSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64MulWideSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64MulWideSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64MulWideUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64MulWideUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_mul_wide_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_MUL_WIDE_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_mul_wide_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_MUL_WIDE_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64MulWideUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64MulWideU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                155,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64MulWideUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64MulWideUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64MulWideUTest>::new_run_wasm64_test_run_wasm_liftoff_i64_mul_wide_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64MulWideUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64MulWideUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_mul_wide_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_MUL_WIDE_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_mul_wide_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_MUL_WIDE_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64MulWideUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64MulWideU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                155,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64MulWideUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64MulWideUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64MulWideUTest>::new_run_wasm64_test_run_wasm_turbofan_i64_mul_wide_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_mul_wide_u(execution_tier: TestExecutionTier) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_wide_arithmetic, true);
    rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
    let global =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_I64.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                1,
                NUMERIC_PREFIX as u8,
                EXPR_I64_MUL_WIDE_U as u8,
                EXPR_GLOBAL_SET as u8,
                0,
            ] as *const [u8; 8] as *const u8,
            __size: 8,
        },
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected_low = i.wrapping_mul(j) as isize;
            let expected_high = unsigned_mul_high64(i, j) as isize;
            let actual_low =
                CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i as isize, j as isize);
            let actual_high = WasmValue::to_i64(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                global,
            ));
            let _cmp = cmp_eq_impl_isize_isize(expected_low, actual_low);
            rt::check!(_cmp, v8_fatal, c"expected_low == actual_low");
            let _cmp = cmp_eq_impl_isize_isize(expected_high, actual_high);
            rt::check!(_cmp, v8_fatal, c"expected_high == actual_high");
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64MulWideUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_MUL_WIDE_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64MulWideUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_MUL_WIDE_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64MulWideUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulWideUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulWideUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulWideUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulWideUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulWideUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64MulWideUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_MUL_WIDE_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64MulWideUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64MulWideUTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64MulWideUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64MulWideUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64MulWideUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64MulWideUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulWideUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulWideUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulWideUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulWideUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulWideUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64MulWideUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_MUL_WIDE_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64MulWideUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64MulWideUTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64MulWideUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64MulWideUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64MulWideUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_shl_use_only_low_word(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHL_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_shl_use_only_low_word_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHL_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64ShlUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                177,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest>::new_run_wasm64_test_run_wasm_liftoff_i64_shl_use_only_low_word_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_shl_use_only_low_word(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHL_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_shl_use_only_low_word_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHL_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64ShlUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    177,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                177,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                177,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest>::new_run_wasm64_test_run_wasm_turbofan_i64_shl_use_only_low_word_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_shl_use_only_low_word(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_SHL as u8, EXPR_I32_CONVERT_I64 as u8]
                as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected = shl_with_wraparound_isize(i, j) as i32;
            check_eq!(
                expected,
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i, j),
                c"expected == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHL_USE_ONLY_LOW_WORD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHL_USE_ONLY_LOW_WORD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHL_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64ShlUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHL_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64ShlUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_shr_use_only_low_word(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHR_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_shr_use_only_low_word_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHR_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64ShrUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    189,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                189,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                189,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest>::new_run_wasm64_test_run_wasm_liftoff_i64_shr_use_only_low_word_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_shr_use_only_low_word(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHR_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_shr_use_only_low_word_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHR_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64ShrUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    189,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                189,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                189,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest>::new_run_wasm64_test_run_wasm_turbofan_i64_shr_use_only_low_word_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_shr_use_only_low_word(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                1,
                EXPR_I64_SHR_U as u8,
                EXPR_I32_CONVERT_I64 as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected = (i >> (j & 0x3F)) as i32;
            check_eq!(
                expected,
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i as isize, j as isize),
                c"expected == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHR_USE_ONLY_LOW_WORD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHR_USE_ONLY_LOW_WORD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHR_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64ShrUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHR_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64ShrUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_sar_use_only_low_word(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SAR_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_sar_use_only_low_word_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SAR_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64SarUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                201,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest>::new_run_wasm64_test_run_wasm_liftoff_i64_sar_use_only_low_word_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_sar_use_only_low_word(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SAR_USE_ONLY_LOW_WORD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_sar_use_only_low_word_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SAR_USE_ONLY_LOW_WORD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64SarUseOnlyLowWord".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                201,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest>::new_run_wasm64_test_run_wasm_turbofan_i64_sar_use_only_low_word_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_sar_use_only_low_word(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                1,
                EXPR_I64_SHR_S as u8,
                EXPR_I32_CONVERT_I64 as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected = (i >> (j & 0x3F)) as i32;
            check_eq!(
                expected,
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i, j),
                c"expected == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SAR_USE_ONLY_LOW_WORD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SAR_USE_ONLY_LOW_WORD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SAR_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64SarUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SAR_USE_ONLY_LOW_WORD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64SarUseOnlyLowWordTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64DivSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64DivSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_div_s(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_div_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64DivSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64DivS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    213,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                213,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                213,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64DivSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64DivSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64DivSTest>::new_run_wasm64_test_run_wasm_liftoff_i64_div_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64DivSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64DivSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_div_s(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_div_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64DivSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64DivS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    213,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                213,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                213,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64DivSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64DivSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64DivSTest>::new_run_wasm64_test_run_wasm_turbofan_i64_div_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_div_s(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_DIV_S as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            if j == 0 {
                check_trap64!(
                    &CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i, j),
                    c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i, j))) & 0xFFFFFFFFFFFFFFFF"
                );
            } else if j == -1 && i == isize::MIN {
                check_trap64!(
                    &CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i, j),
                    c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i, j))) & 0xFFFFFFFFFFFFFFFF"
                );
            } else {
                let _cmp = cmp_eq_impl_isize_isize(
                    rt::div(i, j),
                    CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i, j),
                );
                rt::check!(_cmp, v8_fatal, c"i / j == r.Call(i, j)");
            }
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64DivSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64DivSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64DivSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64DivSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64DivSTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64DivSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64DivSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64DivSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64DivSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64DivSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64DivSTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64DivSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64DivSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64DivSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64DivSTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64DivSTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_div_s_trap(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_S_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_div_s_trap_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_S_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64DivSTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64DivS_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                229,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64DivSTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64DivSTrapTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64DivSTrapTest>::new_run_wasm64_test_run_wasm_liftoff_i64_div_s_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64DivSTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64DivSTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_div_s_trap(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_S_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_div_s_trap_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_S_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64DivSTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64DivS_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                229,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64DivSTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64DivSTrapTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64DivSTrapTest>::new_run_wasm64_test_run_wasm_turbofan_i64_div_s_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_div_s_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_DIV_S as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let _cmp =
        cmp_eq_impl_isize_i32(0, CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, 0, 100));
    rt::check!(_cmp, v8_fatal, c"0 == r.Call(int64_t{0}, int64_t{100})");
    check_trap64!(
        &CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, 100, 0),
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(int64_t{100}, int64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    check_trap64!(
        &CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, -1001, 0),
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(int64_t{-1001}, int64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    check_trap64!(&CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, isize::MIN, -1), c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(std::numeric_limits<int64_t>::min(), int64_t{-1}))) & 0xFFFFFFFFFFFFFFFF");
    check_trap64!(&CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, isize::MIN, 0), c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(std::numeric_limits<int64_t>::min(), int64_t{0}))) & 0xFFFFFFFFFFFFFFFF");
}

impl RunWasm64TestRunWasmLiftoffI64DivSTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_S_TRAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64DivSTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_S_TRAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64DivSTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSTrapTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSTrapTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSTrapTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSTrapTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSTrapTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_S_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64DivSTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64DivSTrapTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64DivSTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64DivSTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64DivSTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64DivSTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSTrapTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSTrapTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSTrapTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSTrapTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSTrapTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_S_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64DivSTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64DivSTrapTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64DivSTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64DivSTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64DivSTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_div_s_byzero_const(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_S_BYZERO_CONST_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_div_s_byzero_const_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_S_BYZERO_CONST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64DivS_Byzero_Const".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                239,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest>::new_run_wasm64_test_run_wasm_liftoff_i64_div_s_byzero_const_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_div_s_byzero_const(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_S_BYZERO_CONST_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_div_s_byzero_const_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_S_BYZERO_CONST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64DivS_Byzero_Const".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                239,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest>::new_run_wasm64_test_run_wasm_turbofan_i64_div_s_byzero_const_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_div_s_byzero_const(execution_tier: TestExecutionTier) {
    for denom in -2..8i8 {
        rt::object!(r = WasmRunner::<isize, isize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I64_CONST as u8,
                    denom as u8 & ((1i32 << 7) - 1) as u8,
                    EXPR_I64_DIV_S as u8,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        for val in -7..8isize {
            if denom == 0 {
                check_trap64!(
                    &CommonWasmRunner::<isize, isize>::call_4(r as *mut CommonWasmRunner<isize, isize>, val),
                    c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(val))) & 0xFFFFFFFFFFFFFFFF"
                );
            } else {
                let _cmp = cmp_eq_impl_isize_isize(
                    rt::div(val, denom as isize),
                    CommonWasmRunner::<isize, isize>::call_4(r as *mut CommonWasmRunner<isize, isize>, val),
                );
                rt::check!(_cmp, v8_fatal, c"val / denom == r.Call(val)");
            }
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_S_BYZERO_CONST_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_S_BYZERO_CONST_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_S_BYZERO_CONST_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64DivSByzeroConstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_S_BYZERO_CONST_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64DivSByzeroConstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64DivUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64DivUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_div_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_div_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64DivUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64DivU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    253,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                253,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64DivUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64DivUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64DivUTest>::new_run_wasm64_test_run_wasm_liftoff_i64_div_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64DivUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64DivUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_div_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_div_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64DivUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64DivU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    253,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                253,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64DivUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64DivUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64DivUTest>::new_run_wasm64_test_run_wasm_turbofan_i64_div_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_div_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerUsizeUsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_DIV_U as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            if j == 0 {
                check_trap64_2!(
                    &CommonWasmRunnerUsizeUsize::call_usize(r as *mut CommonWasmRunnerUsizeUsize, i, j),
                    c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i, j))) & 0xFFFFFFFFFFFFFFFF"
                );
            } else {
                check_eq_3!(
                    i / j,
                    CommonWasmRunnerUsizeUsize::call_usize(r as *mut CommonWasmRunnerUsizeUsize, i, j),
                    c"i / j == r.Call(i, j)"
                );
            }
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64DivUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64DivUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64DivUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64DivUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64DivUTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64DivUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64DivUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64DivUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64DivUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64DivUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64DivUTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64DivUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64DivUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64DivUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64DivUTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64DivUTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_div_u_trap(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_U_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_div_u_trap_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_U_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64DivUTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64DivU_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                267,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64DivUTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64DivUTrapTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64DivUTrapTest>::new_run_wasm64_test_run_wasm_liftoff_i64_div_u_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64DivUTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64DivUTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_div_u_trap(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_U_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_div_u_trap_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_U_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64DivUTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64DivU_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                267,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64DivUTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64DivUTrapTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64DivUTrapTest>::new_run_wasm64_test_run_wasm_turbofan_i64_div_u_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_div_u_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerUsizeUsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_DIV_U as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let _cmp =
        cmp_eq_impl_i32_usize(0, CommonWasmRunnerUsizeUsize::call_usize(r as *mut CommonWasmRunnerUsizeUsize, 0, 100));
    rt::check!(_cmp, v8_fatal, c"0 == r.Call(uint64_t{0}, uint64_t{100})");
    check_trap64_2!(
        &CommonWasmRunnerUsizeUsize::call_usize(r as *mut CommonWasmRunnerUsizeUsize, 100, 0),
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(uint64_t{100}, uint64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    check_trap64_2!(
        &CommonWasmRunnerUsizeUsize::call_usize(r as *mut CommonWasmRunnerUsizeUsize, 1001, 0),
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(uint64_t{1001}, uint64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    check_trap64_2!(&CommonWasmRunnerUsizeUsize::call_usize(r as *mut CommonWasmRunnerUsizeUsize, usize::MAX, 0), c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(std::numeric_limits<uint64_t>::max(), uint64_t{0}))) & 0xFFFFFFFFFFFFFFFF");
}

impl RunWasm64TestRunWasmLiftoffI64DivUTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_U_TRAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64DivUTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_U_TRAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64DivUTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUTrapTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUTrapTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUTrapTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUTrapTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUTrapTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_U_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64DivUTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64DivUTrapTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64DivUTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64DivUTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64DivUTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64DivUTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUTrapTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUTrapTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUTrapTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUTrapTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUTrapTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_U_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64DivUTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64DivUTrapTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64DivUTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64DivUTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64DivUTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_div_u_byzero_const(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_U_BYZERO_CONST_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_div_u_byzero_const_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_U_BYZERO_CONST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64DivU_Byzero_Const".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    276,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                276,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                276,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest>::new_run_wasm64_test_run_wasm_liftoff_i64_div_u_byzero_const_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_div_u_byzero_const(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_U_BYZERO_CONST_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_div_u_byzero_const_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_U_BYZERO_CONST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64DivU_Byzero_Const".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    276,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                276,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                276,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest>::new_run_wasm64_test_run_wasm_turbofan_i64_div_u_byzero_const_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_div_u_byzero_const(execution_tier: TestExecutionTier) {
    for denom in 0xFFFFFFFFFFFFFFFE..8usize {
        rt::object!(r = WasmRunner::<usize, usize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I64_CONST as u8,
                    (denom & ((1i32 << 7) - 1) as usize) as u8,
                    EXPR_I64_DIV_U as u8,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        for val in 0xFFFFFFFFFFFFFFF0..8usize {
            if denom == 0 {
                check_trap64_2!(
                    &CommonWasmRunner::<usize, usize>::call_6(r as *mut CommonWasmRunner<usize, usize>, val),
                    c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(val))) & 0xFFFFFFFFFFFFFFFF"
                );
            } else {
                check_eq_3!(
                    rt::div(val, denom),
                    CommonWasmRunner::<usize, usize>::call_6(r as *mut CommonWasmRunner<usize, usize>, val),
                    c"val / denom == r.Call(val)"
                );
            }
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_U_BYZERO_CONST_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_U_BYZERO_CONST_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_DIV_U_BYZERO_CONST_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64DivUByzeroConstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_DIV_U_BYZERO_CONST_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64DivUByzeroConstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64RemSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64RemSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_rem_s(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_rem_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64RemSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64RemS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    291,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                291,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                291,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64RemSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64RemSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64RemSTest>::new_run_wasm64_test_run_wasm_liftoff_i64_rem_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64RemSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64RemSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_rem_s(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_rem_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64RemSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64RemS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    291,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                291,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                291,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64RemSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64RemSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64RemSTest>::new_run_wasm64_test_run_wasm_turbofan_i64_rem_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_rem_s(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_REM_S as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            if j == 0 {
                check_trap64!(
                    &CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i, j),
                    c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i, j))) & 0xFFFFFFFFFFFFFFFF"
                );
            } else if j == -1 {
                let _cmp = cmp_eq_impl_isize_i32(
                    0,
                    CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i, j),
                );
                rt::check!(_cmp, v8_fatal, c"0 == r.Call(i, j)");
            } else {
                let _cmp = cmp_eq_impl_isize_isize(
                    rt::rem(i, j),
                    CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i, j),
                );
                rt::check!(_cmp, v8_fatal, c"i % j == r.Call(i, j)");
            }
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64RemSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64RemSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64RemSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64RemSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64RemSTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64RemSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64RemSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64RemSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64RemSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64RemSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64RemSTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64RemSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64RemSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64RemSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64RemSTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64RemSTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_rem_s_trap(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_S_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_rem_s_trap_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_S_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64RemSTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64RemS_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    307,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                307,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64RemSTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64RemSTrapTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64RemSTrapTest>::new_run_wasm64_test_run_wasm_liftoff_i64_rem_s_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64RemSTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64RemSTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_rem_s_trap(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_S_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_rem_s_trap_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_S_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64RemSTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64RemS_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    307,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                307,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64RemSTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64RemSTrapTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64RemSTrapTest>::new_run_wasm64_test_run_wasm_turbofan_i64_rem_s_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_rem_s_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_REM_S as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let _cmp = cmp_eq_impl_isize_i32(
        33,
        CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, 133, 100),
    );
    rt::check!(_cmp, v8_fatal, c"33 == r.Call(int64_t{133}, int64_t{100})");
    let _cmp = cmp_eq_impl_isize_i32(
        0,
        CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, isize::MIN, -1),
    );
    rt::check!(_cmp, v8_fatal, c"0 == r.Call(std::numeric_limits<int64_t>::min(), int64_t{-1})");
    check_trap64!(
        &CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, 100, 0),
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(int64_t{100}, int64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    check_trap64!(
        &CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, -1001, 0),
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(int64_t{-1001}, int64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    check_trap64!(&CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, isize::MIN, 0), c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(std::numeric_limits<int64_t>::min(), int64_t{0}))) & 0xFFFFFFFFFFFFFFFF");
}

impl RunWasm64TestRunWasmLiftoffI64RemSTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_S_TRAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64RemSTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_S_TRAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64RemSTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemSTrapTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemSTrapTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemSTrapTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemSTrapTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemSTrapTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemSTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_S_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64RemSTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64RemSTrapTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64RemSTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64RemSTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64RemSTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64RemSTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemSTrapTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemSTrapTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemSTrapTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemSTrapTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemSTrapTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemSTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_S_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64RemSTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64RemSTrapTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64RemSTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64RemSTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64RemSTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64RemUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64RemUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_rem_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_rem_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64RemUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64RemU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    317,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                317,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64RemUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64RemUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64RemUTest>::new_run_wasm64_test_run_wasm_liftoff_i64_rem_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64RemUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64RemUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_rem_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_rem_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64RemUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64RemU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    317,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                317,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64RemUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64RemUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64RemUTest>::new_run_wasm64_test_run_wasm_turbofan_i64_rem_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_rem_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerUsizeUsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_REM_U as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            if j == 0 {
                check_trap64_2!(
                    &CommonWasmRunnerUsizeUsize::call_usize(r as *mut CommonWasmRunnerUsizeUsize, i, j),
                    c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i, j))) & 0xFFFFFFFFFFFFFFFF"
                );
            } else {
                check_eq_3!(
                    i % j,
                    CommonWasmRunnerUsizeUsize::call_usize(r as *mut CommonWasmRunnerUsizeUsize, i, j),
                    c"i % j == r.Call(i, j)"
                );
            }
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64RemUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64RemUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64RemUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64RemUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64RemUTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64RemUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64RemUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64RemUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64RemUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64RemUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64RemUTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64RemUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64RemUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64RemUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64RemUTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64RemUTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_rem_u_trap(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_U_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_rem_u_trap_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_U_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64RemUTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64RemU_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    331,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                331,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                331,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64RemUTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64RemUTrapTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64RemUTrapTest>::new_run_wasm64_test_run_wasm_liftoff_i64_rem_u_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64RemUTrapTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64RemUTrapTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_rem_u_trap(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_U_TRAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_rem_u_trap_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_U_TRAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64RemUTrapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64RemU_Trap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    331,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                331,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                331,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64RemUTrapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64RemUTrapTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64RemUTrapTest>::new_run_wasm64_test_run_wasm_turbofan_i64_rem_u_trap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_rem_u_trap(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerUsizeUsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_REM_U as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let _cmp = cmp_eq_impl_i32_usize(
        17,
        CommonWasmRunnerUsizeUsize::call_usize(r as *mut CommonWasmRunnerUsizeUsize, 217, 100),
    );
    rt::check!(_cmp, v8_fatal, c"17 == r.Call(uint64_t{217}, uint64_t{100})");
    check_trap64_2!(
        &CommonWasmRunnerUsizeUsize::call_usize(r as *mut CommonWasmRunnerUsizeUsize, 100, 0),
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(uint64_t{100}, uint64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    check_trap64_2!(
        &CommonWasmRunnerUsizeUsize::call_usize(r as *mut CommonWasmRunnerUsizeUsize, 1001, 0),
        c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(uint64_t{1001}, uint64_t{0}))) & 0xFFFFFFFFFFFFFFFF"
    );
    check_trap64_2!(&CommonWasmRunnerUsizeUsize::call_usize(r as *mut CommonWasmRunnerUsizeUsize, usize::MAX, 0), c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(std::numeric_limits<uint64_t>::max(), uint64_t{0}))) & 0xFFFFFFFFFFFFFFFF");
}

impl RunWasm64TestRunWasmLiftoffI64RemUTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_U_TRAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64RemUTrapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_U_TRAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64RemUTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemUTrapTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemUTrapTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemUTrapTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemUTrapTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemUTrapTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RemUTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REM_U_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64RemUTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64RemUTrapTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64RemUTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64RemUTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64RemUTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64RemUTrapTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemUTrapTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemUTrapTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemUTrapTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemUTrapTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemUTrapTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RemUTrapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REM_U_TRAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64RemUTrapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64RemUTrapTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64RemUTrapTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64RemUTrapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64RemUTrapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64AndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64AndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_and(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_and_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64AndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64And".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    340,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                340,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                340,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64AndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64AndTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64AndTest>::new_run_wasm64_test_run_wasm_liftoff_i64_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64AndTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64AndTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_and(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_AND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_and_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_AND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64AndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64And".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    340,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                340,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                340,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64AndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64AndTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64AndTest>::new_run_wasm64_test_run_wasm_turbofan_i64_and_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_and(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_AND as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = cmp_eq_impl_isize_isize(
                i & j,
                CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i, j),
            );
            rt::check!(_cmp, v8_fatal, c"(i) & (j) == r.Call(i, j)");
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64AndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_AND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64AndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_AND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64AndTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AndTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AndTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AndTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AndTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AndTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64AndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64AndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64AndTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64AndTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64AndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64AndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64AndTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AndTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AndTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AndTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AndTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AndTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64AndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_AND_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64AndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64AndTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64AndTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64AndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64AndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64IorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64IorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_ior(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_IOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_ior_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_IOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64IorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Ior".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64IorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64IorTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64IorTest>::new_run_wasm64_test_run_wasm_liftoff_i64_ior_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64IorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64IorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_ior(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_IOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_ior_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_IOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64IorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Ior".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    348,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                348,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                348,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64IorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64IorTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64IorTest>::new_run_wasm64_test_run_wasm_turbofan_i64_ior_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_ior(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_IOR as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = cmp_eq_impl_isize_isize(
                i | j,
                CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i, j),
            );
            rt::check!(_cmp, v8_fatal, c"(i) | (j) == r.Call(i, j)");
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64IorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_IOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64IorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_IOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64IorTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64IorTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64IorTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64IorTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64IorTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64IorTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64IorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_IOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64IorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64IorTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64IorTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64IorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64IorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64IorTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64IorTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64IorTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64IorTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64IorTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64IorTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64IorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_IOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64IorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64IorTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64IorTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64IorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64IorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64XorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64XorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_xor(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_xor_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64XorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Xor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                356,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64XorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64XorTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64XorTest>::new_run_wasm64_test_run_wasm_liftoff_i64_xor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64XorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64XorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_xor(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_XOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_xor_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_XOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64XorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Xor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                356,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64XorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64XorTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64XorTest>::new_run_wasm64_test_run_wasm_turbofan_i64_xor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_xor(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_XOR as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = cmp_eq_impl_isize_isize(
                i ^ j,
                CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i, j),
            );
            rt::check!(_cmp, v8_fatal, c"(i) ^ (j) == r.Call(i, j)");
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64XorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_XOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64XorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_XOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64XorTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64XorTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64XorTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64XorTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64XorTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64XorTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64XorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64XorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64XorTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64XorTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64XorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64XorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64XorTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64XorTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64XorTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64XorTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64XorTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64XorTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64XorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_XOR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64XorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64XorTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64XorTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64XorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64XorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ShlTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64ShlTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_shl(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_shl_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64ShlTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Shl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    364,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                364,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                364,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64ShlTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64ShlTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64ShlTest>::new_run_wasm64_test_run_wasm_liftoff_i64_shl_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ShlTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64ShlTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_shl(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_shl_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64ShlTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Shl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    364,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                364,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                364,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64ShlTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64ShlTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64ShlTest>::new_run_wasm64_test_run_wasm_turbofan_i64_shl_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_shl(execution_tier: TestExecutionTier) {
    {
        rt::object!(r = WasmRunnerUsizeUsize::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_SHL as u8] as *const [u8; 5]
                    as *const u8,
                __size: 5,
            },
        );
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::uint64_vector();
            for j in rt::values(range_2.begin(), range_2.end()) {
                let expected = i << (j & 0x3F);
                check_eq_3!(
                    expected,
                    CommonWasmRunnerUsizeUsize::call_usize(r as *mut CommonWasmRunnerUsizeUsize, i, j),
                    c"expected == r.Call(i, j)"
                );
            }
        }
    }
    {
        rt::object!(r = WasmRunner::<usize, isize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I64_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_SHL as u8,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            check_eq_3!(
                i,
                CommonWasmRunner::<usize, isize>::call_6(r as *mut CommonWasmRunner<usize, isize>, i as isize),
                c"i << 0 == r.Call(i)"
            );
        }
    }
    {
        rt::object!(r = WasmRunner::<usize, isize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I64_CONST as u8,
                    32 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_SHL as u8,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            check_eq_3!(
                i << 32,
                CommonWasmRunner::<usize, isize>::call_6(r as *mut CommonWasmRunner<usize, isize>, i as isize),
                c"i << 32 == r.Call(i)"
            );
        }
    }
    {
        rt::object!(r = WasmRunner::<usize, isize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I64_CONST as u8,
                    20 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_SHL as u8,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            check_eq_3!(
                i << 20,
                CommonWasmRunner::<usize, isize>::call_6(r as *mut CommonWasmRunner<usize, isize>, i as isize),
                c"i << 20 == r.Call(i)"
            );
        }
    }
    {
        rt::object!(r = WasmRunner::<usize, isize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I64_CONST as u8,
                    40 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_SHL as u8,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            check_eq_3!(
                i << 40,
                CommonWasmRunner::<usize, isize>::call_6(r as *mut CommonWasmRunner<usize, isize>, i as isize),
                c"i << 40 == r.Call(i)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64ShlTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64ShlTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ShlTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShlTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShlTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShlTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShlTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShlTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShlTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64ShlTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64ShlTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64ShlTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64ShlTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64ShlTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ShlTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShlTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShlTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShlTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShlTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShlTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShlTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64ShlTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64ShlTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64ShlTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64ShlTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64ShlTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ShrUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64ShrUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_shr_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHR_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_shr_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHR_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64ShrUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64ShrU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    398,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                398,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                398,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64ShrUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64ShrUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64ShrUTest>::new_run_wasm64_test_run_wasm_liftoff_i64_shr_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ShrUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64ShrUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_shr_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHR_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_shr_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHR_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64ShrUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64ShrU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    398,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                398,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                398,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64ShrUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64ShrUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64ShrUTest>::new_run_wasm64_test_run_wasm_turbofan_i64_shr_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_shr_u(execution_tier: TestExecutionTier) {
    {
        rt::object!(r = WasmRunnerUsizeUsize::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_SHR_U as u8] as *const [u8; 5]
                    as *const u8,
                __size: 5,
            },
        );
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::uint64_vector();
            for j in rt::values(range_2.begin(), range_2.end()) {
                let expected = i >> (j & 0x3F);
                check_eq_3!(
                    expected,
                    CommonWasmRunnerUsizeUsize::call_usize(r as *mut CommonWasmRunnerUsizeUsize, i, j),
                    c"expected == r.Call(i, j)"
                );
            }
        }
    }
    {
        rt::object!(r = WasmRunner::<usize, isize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I64_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_SHR_U as u8,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            check_eq_3!(
                i,
                CommonWasmRunner::<usize, isize>::call_6(r as *mut CommonWasmRunner<usize, isize>, i as isize),
                c"i >> 0 == r.Call(i)"
            );
        }
    }
    {
        rt::object!(r = WasmRunner::<usize, isize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I64_CONST as u8,
                    32 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_SHR_U as u8,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            check_eq_3!(
                i >> 32,
                CommonWasmRunner::<usize, isize>::call_6(r as *mut CommonWasmRunner<usize, isize>, i as isize),
                c"i >> 32 == r.Call(i)"
            );
        }
    }
    {
        rt::object!(r = WasmRunner::<usize, isize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I64_CONST as u8,
                    20 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_SHR_U as u8,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            check_eq_3!(
                i >> 20,
                CommonWasmRunner::<usize, isize>::call_6(r as *mut CommonWasmRunner<usize, isize>, i as isize),
                c"i >> 20 == r.Call(i)"
            );
        }
    }
    {
        rt::object!(r = WasmRunner::<usize, isize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I64_CONST as u8,
                    40 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_SHR_U as u8,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        let range = ValueHelper::uint64_vector();
        for i in rt::values(range.begin(), range.end()) {
            check_eq_3!(
                i >> 40,
                CommonWasmRunner::<usize, isize>::call_6(r as *mut CommonWasmRunner<usize, isize>, i as isize),
                c"i >> 40 == r.Call(i)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64ShrUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHR_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64ShrUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHR_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ShrUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHR_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64ShrUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64ShrUTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64ShrUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64ShrUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64ShrUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ShrUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHR_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64ShrUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64ShrUTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64ShrUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64ShrUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64ShrUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ShrSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64ShrSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_shr_s(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHR_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_shr_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHR_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64ShrSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64ShrS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    432,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                432,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64ShrSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64ShrSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64ShrSTest>::new_run_wasm64_test_run_wasm_liftoff_i64_shr_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ShrSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64ShrSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_shr_s(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHR_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_shr_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHR_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64ShrSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64ShrS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    432,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                432,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                432,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64ShrSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64ShrSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64ShrSTest>::new_run_wasm64_test_run_wasm_turbofan_i64_shr_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_shr_s(execution_tier: TestExecutionTier) {
    {
        rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_SHR_S as u8] as *const [u8; 5]
                    as *const u8,
                __size: 5,
            },
        );
        let range = ValueHelper::int64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::int64_vector();
            for j in rt::values(range_2.begin(), range_2.end()) {
                let expected = i >> (j & 0x3F);
                let _cmp = cmp_eq_impl_isize_isize(
                    expected,
                    CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i, j),
                );
                rt::check!(_cmp, v8_fatal, c"expected == r.Call(i, j)");
            }
        }
    }
    {
        rt::object!(r = WasmRunner::<isize, isize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I64_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_SHR_S as u8,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        let range = ValueHelper::int64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let _cmp = cmp_eq_impl_isize_isize(
                i,
                CommonWasmRunner::<isize, isize>::call_4(r as *mut CommonWasmRunner<isize, isize>, i),
            );
            rt::check!(_cmp, v8_fatal, c"i >> 0 == r.Call(i)");
        }
    }
    {
        rt::object!(r = WasmRunner::<isize, isize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I64_CONST as u8,
                    32 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_SHR_S as u8,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        let range = ValueHelper::int64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let _cmp = cmp_eq_impl_isize_isize(
                i >> 32,
                CommonWasmRunner::<isize, isize>::call_4(r as *mut CommonWasmRunner<isize, isize>, i),
            );
            rt::check!(_cmp, v8_fatal, c"i >> 32 == r.Call(i)");
        }
    }
    {
        rt::object!(r = WasmRunner::<isize, isize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I64_CONST as u8,
                    20 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_SHR_S as u8,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        let range = ValueHelper::int64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let _cmp = cmp_eq_impl_isize_isize(
                i >> 20,
                CommonWasmRunner::<isize, isize>::call_4(r as *mut CommonWasmRunner<isize, isize>, i),
            );
            rt::check!(_cmp, v8_fatal, c"i >> 20 == r.Call(i)");
        }
    }
    {
        rt::object!(r = WasmRunner::<isize, isize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I64_CONST as u8,
                    40 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_SHR_S as u8,
                ] as *const [u8; 5] as *const u8,
                __size: 5,
            },
        );
        let range = ValueHelper::int64_vector();
        for i in rt::values(range.begin(), range.end()) {
            let _cmp = cmp_eq_impl_isize_isize(
                i >> 40,
                CommonWasmRunner::<isize, isize>::call_4(r as *mut CommonWasmRunner<isize, isize>, i),
            );
            rt::check!(_cmp, v8_fatal, c"i >> 40 == r.Call(i)");
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64ShrSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHR_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64ShrSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHR_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ShrSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ShrSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_SHR_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64ShrSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64ShrSTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64ShrSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64ShrSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64ShrSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ShrSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ShrSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_SHR_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64ShrSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64ShrSTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64ShrSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64ShrSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64ShrSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64EqTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64EqTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_eq(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_EQ_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_eq_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_EQ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64EqTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Eq".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    466,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                466,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                466,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64EqTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64EqTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64EqTest>::new_run_wasm64_test_run_wasm_liftoff_i64_eq_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64EqTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64EqTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_eq(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_EQ_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_eq_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_EQ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64EqTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Eq".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    466,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                466,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                466,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64EqTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64EqTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64EqTest>::new_run_wasm64_test_run_wasm_turbofan_i64_eq_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_eq(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_EQ as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            check_eq!(
                if i == j { 1 } else { 0 },
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i, j),
                c"i == j ? 1 : 0 == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64EqTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_EQ_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64EqTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_EQ_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64EqTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64EqTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64EqTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64EqTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64EqTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64EqTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64EqTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_EQ_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64EqTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64EqTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64EqTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64EqTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64EqTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64EqTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64EqTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64EqTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64EqTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64EqTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64EqTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64EqTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_EQ_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64EqTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64EqTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64EqTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64EqTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64EqTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64NeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64NeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_ne(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_NE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_ne_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_NE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64NeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Ne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    474,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                474,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                474,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64NeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64NeTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64NeTest>::new_run_wasm64_test_run_wasm_liftoff_i64_ne_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64NeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64NeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_ne(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_NE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_ne_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_NE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64NeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Ne".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    474,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                474,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                474,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64NeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64NeTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64NeTest>::new_run_wasm64_test_run_wasm_turbofan_i64_ne_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_ne(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_NE as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            check_eq!(
                if i != j { 1 } else { 0 },
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i, j),
                c"i != j ? 1 : 0 == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64NeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_NE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64NeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_NE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64NeTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64NeTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64NeTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64NeTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64NeTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64NeTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64NeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_NE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64NeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64NeTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64NeTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64NeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64NeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64NeTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64NeTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64NeTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64NeTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64NeTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64NeTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64NeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_NE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64NeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64NeTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64NeTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64NeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64NeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64LtSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64LtSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_lt_s(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LT_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_lt_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LT_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64LtSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64LtS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                482,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                482,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64LtSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64LtSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64LtSTest>::new_run_wasm64_test_run_wasm_liftoff_i64_lt_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64LtSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64LtSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_lt_s(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LT_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_lt_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LT_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64LtSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64LtS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                482,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                482,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64LtSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64LtSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64LtSTest>::new_run_wasm64_test_run_wasm_turbofan_i64_lt_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_lt_s(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_LT_S as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            check_eq!(
                if i < j { 1 } else { 0 },
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i, j),
                c"i < j ? 1 : 0 == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64LtSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LT_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64LtSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LT_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64LtSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LtSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LtSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LtSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LtSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LtSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LtSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LT_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64LtSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64LtSTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64LtSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64LtSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64LtSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64LtSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LtSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LtSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LtSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LtSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LtSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LtSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LT_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64LtSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64LtSTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64LtSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64LtSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64LtSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64LeSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64LeSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_le_s(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LE_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_le_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LE_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64LeSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64LeS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                490,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64LeSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64LeSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64LeSTest>::new_run_wasm64_test_run_wasm_liftoff_i64_le_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64LeSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64LeSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_le_s(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LE_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_le_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LE_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64LeSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64LeS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                490,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64LeSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64LeSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64LeSTest>::new_run_wasm64_test_run_wasm_turbofan_i64_le_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_le_s(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_LE_S as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            check_eq!(
                if i <= j { 1 } else { 0 },
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i, j),
                c"i <= j ? 1 : 0 == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64LeSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LE_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64LeSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LE_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64LeSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LeSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LeSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LeSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LeSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LeSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LeSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LE_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64LeSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64LeSTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64LeSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64LeSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64LeSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64LeSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LeSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LeSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LeSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LeSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LeSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LeSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LE_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64LeSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64LeSTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64LeSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64LeSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64LeSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64LtUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64LtUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_lt_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LT_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_lt_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LT_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64LtUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64LtU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    498,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                498,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                498,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64LtUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64LtUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64LtUTest>::new_run_wasm64_test_run_wasm_liftoff_i64_lt_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64LtUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64LtUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_lt_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LT_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_lt_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LT_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64LtUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64LtU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    498,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                498,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                498,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64LtUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64LtUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64LtUTest>::new_run_wasm64_test_run_wasm_turbofan_i64_lt_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_lt_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_LT_U as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            check_eq!(
                if i < j { 1 } else { 0 },
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i as isize, j as isize),
                c"i < j ? 1 : 0 == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64LtUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LT_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64LtUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LT_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64LtUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LtUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LtUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LtUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LtUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LtUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LtUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LT_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64LtUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64LtUTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64LtUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64LtUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64LtUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64LtUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LtUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LtUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LtUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LtUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LtUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LtUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LT_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64LtUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64LtUTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64LtUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64LtUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64LtUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64LeUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64LeUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_le_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LE_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_le_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LE_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64LeUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64LeU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    506,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                506,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                506,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64LeUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64LeUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64LeUTest>::new_run_wasm64_test_run_wasm_liftoff_i64_le_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64LeUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64LeUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_le_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LE_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_le_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LE_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64LeUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64LeU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    506,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                506,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                506,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64LeUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64LeUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64LeUTest>::new_run_wasm64_test_run_wasm_turbofan_i64_le_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_le_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_LE_U as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            check_eq!(
                if i <= j { 1 } else { 0 },
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i as isize, j as isize),
                c"i <= j ? 1 : 0 == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64LeUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LE_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64LeUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LE_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64LeUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LeUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LeUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LeUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LeUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LeUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64LeUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_LE_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64LeUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64LeUTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64LeUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64LeUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64LeUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64LeUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LeUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LeUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LeUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LeUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LeUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64LeUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_LE_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64LeUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64LeUTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64LeUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64LeUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64LeUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64GtSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64GtSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_gt_s(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GT_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_gt_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GT_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64GtSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64GtS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    514,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                514,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                514,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64GtSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64GtSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64GtSTest>::new_run_wasm64_test_run_wasm_liftoff_i64_gt_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64GtSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64GtSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_gt_s(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GT_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_gt_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GT_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64GtSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64GtS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    514,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                514,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                514,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64GtSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64GtSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64GtSTest>::new_run_wasm64_test_run_wasm_turbofan_i64_gt_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_gt_s(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_GT_S as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            check_eq!(
                if i > j { 1 } else { 0 },
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i, j),
                c"i > j ? 1 : 0 == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64GtSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GT_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64GtSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GT_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64GtSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GtSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GtSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GtSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GtSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GtSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GtSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GT_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64GtSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64GtSTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64GtSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64GtSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64GtSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64GtSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GtSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GtSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GtSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GtSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GtSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GtSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GT_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64GtSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64GtSTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64GtSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64GtSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64GtSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64GeSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64GeSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_ge_s(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GE_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_ge_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GE_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64GeSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64GeS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    522,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                522,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                522,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64GeSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64GeSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64GeSTest>::new_run_wasm64_test_run_wasm_liftoff_i64_ge_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64GeSTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64GeSTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_ge_s(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GE_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_ge_s_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GE_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64GeSTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64GeS".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    522,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                522,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                522,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64GeSTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64GeSTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64GeSTest>::new_run_wasm64_test_run_wasm_turbofan_i64_ge_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_ge_s(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_GE_S as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            check_eq!(
                if i >= j { 1 } else { 0 },
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i, j),
                c"i >= j ? 1 : 0 == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64GeSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GE_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64GeSTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GE_S_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64GeSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GeSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GeSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GeSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GeSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GeSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GeSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GE_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64GeSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64GeSTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64GeSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64GeSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64GeSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64GeSTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GeSTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GeSTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GeSTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GeSTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GeSTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GeSTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GE_S_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64GeSTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64GeSTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64GeSTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64GeSTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64GeSTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64GtUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64GtUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_gt_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GT_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_gt_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GT_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64GtUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64GtU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64GtUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64GtUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64GtUTest>::new_run_wasm64_test_run_wasm_liftoff_i64_gt_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64GtUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64GtUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_gt_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GT_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_gt_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GT_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64GtUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64GtU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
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
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64GtUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64GtUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64GtUTest>::new_run_wasm64_test_run_wasm_turbofan_i64_gt_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_gt_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_GT_U as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            check_eq!(
                if i > j { 1 } else { 0 },
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i as isize, j as isize),
                c"i > j ? 1 : 0 == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64GtUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GT_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64GtUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GT_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64GtUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GtUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GtUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GtUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GtUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GtUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GtUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GT_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64GtUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64GtUTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64GtUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64GtUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64GtUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64GtUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GtUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GtUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GtUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GtUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GtUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GtUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GT_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64GtUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64GtUTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64GtUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64GtUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64GtUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64GeUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64GeUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_ge_u(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GE_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_ge_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GE_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64GeUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64GeU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    538,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                538,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                538,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64GeUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64GeUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64GeUTest>::new_run_wasm64_test_run_wasm_liftoff_i64_ge_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64GeUTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64GeUTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_ge_u(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GE_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_ge_u_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GE_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64GeUTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64GeU".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    538,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                538,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                538,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64GeUTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64GeUTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64GeUTest>::new_run_wasm64_test_run_wasm_turbofan_i64_ge_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_ge_u(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_GE_U as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            check_eq!(
                if i >= j { 1 } else { 0 },
                CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, i as isize, j as isize),
                c"i >= j ? 1 : 0 == r.Call(i, j)"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64GeUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GE_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64GeUTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GE_U_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64GeUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GeUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GeUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GeUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GeUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GeUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GeUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GE_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64GeUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64GeUTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64GeUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64GeUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64GeUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64GeUTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GeUTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GeUTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GeUTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GeUTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GeUTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GeUTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GE_U_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64GeUTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64GeUTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64GeUTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64GeUTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64GeUTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI32ConvertI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI32ConvertI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_convert_i64(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I32_CONVERT_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i32_convert_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I32_CONVERT_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI32ConvertI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I32ConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    546,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                546,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                546,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI32ConvertI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI32ConvertI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI32ConvertI64Test>::new_run_wasm64_test_run_wasm_liftoff_i32_convert_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI32ConvertI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI32ConvertI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i32_convert_i64(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I32_CONVERT_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i32_convert_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I32_CONVERT_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI32ConvertI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I32ConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    546,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                546,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                546,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI32ConvertI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI32ConvertI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI32ConvertI64Test>::new_run_wasm64_test_run_wasm_turbofan_i32_convert_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i32_convert_i64(execution_tier: TestExecutionTier) {
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I64_CONST as u8,
                    ((i & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    ((i >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                    EXPR_I32_CONVERT_I64 as u8,
                ] as *const [u8; 12] as *const u8,
                __size: 12,
            },
        );
        check_eq!(
            i as i32,
            CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>),
            c"static_cast<int32_t>(i) == r.Call()"
        );
    }
}

impl RunWasm64TestRunWasmLiftoffI32ConvertI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I32_CONVERT_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI32ConvertI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I32_CONVERT_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI32ConvertI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI32ConvertI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI32ConvertI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI32ConvertI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI32ConvertI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI32ConvertI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI32ConvertI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I32_CONVERT_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI32ConvertI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI32ConvertI64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI32ConvertI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI32ConvertI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI32ConvertI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI32ConvertI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI32ConvertI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI32ConvertI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI32ConvertI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI32ConvertI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI32ConvertI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI32ConvertI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I32_CONVERT_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI32ConvertI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI32ConvertI64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI32ConvertI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI32ConvertI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI32ConvertI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SConvertI32Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64SConvertI32Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_convert_i32(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_I32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_s_convert_i32_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_I32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64SConvertI32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64SConvertI32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    554,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                554,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                554,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64SConvertI32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64SConvertI32Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64SConvertI32Test>::new_run_wasm64_test_run_wasm_liftoff_i64_s_convert_i32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SConvertI32Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64SConvertI32Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_convert_i32(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_I32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_s_convert_i32_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_I32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64SConvertI32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64SConvertI32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    554,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                554,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                554,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64SConvertI32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64SConvertI32Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64SConvertI32Test>::new_run_wasm64_test_run_wasm_turbofan_i64_s_convert_i32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_s_convert_i32(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<isize, i32>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_I64_S_CONVERT_I32 as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let range = ValueHelper::int32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let _cmp = cmp_eq_impl_isize_isize(
            i as isize,
            CommonWasmRunner::<isize, i32>::call_4(r as *mut CommonWasmRunner<isize, i32>, i),
        );
        rt::check!(_cmp, v8_fatal, c"static_cast<int64_t>(i) == r.Call(i)");
    }
}

impl RunWasm64TestRunWasmLiftoffI64SConvertI32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_I32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64SConvertI32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_I32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SConvertI32TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertI32Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertI32Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertI32Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertI32Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertI32Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertI32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_I32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64SConvertI32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64SConvertI32TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64SConvertI32Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64SConvertI32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64SConvertI32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SConvertI32TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertI32Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertI32Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertI32Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertI32Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertI32Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertI32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_I32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64SConvertI32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64SConvertI32TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64SConvertI32Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64SConvertI32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64SConvertI32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64UConvertI32Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64UConvertI32Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_u_convert_i32(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_I32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_u_convert_i32_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_I32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64UConvertI32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64UConvertI32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    560,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                560,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                560,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64UConvertI32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64UConvertI32Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64UConvertI32Test>::new_run_wasm64_test_run_wasm_liftoff_i64_u_convert_i32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64UConvertI32Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64UConvertI32Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_u_convert_i32(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_I32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_u_convert_i32_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_I32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64UConvertI32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64UConvertI32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    560,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                560,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                560,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64UConvertI32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64UConvertI32Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64UConvertI32Test>::new_run_wasm64_test_run_wasm_turbofan_i64_u_convert_i32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_u_convert_i32(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<isize, u32>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_I64_U_CONVERT_I32 as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let range = ValueHelper::uint32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let _cmp = cmp_eq_impl_isize_isize(
            i as isize,
            CommonWasmRunner::<isize, u32>::call_4(r as *mut CommonWasmRunner<isize, u32>, i),
        );
        rt::check!(_cmp, v8_fatal, c"static_cast<int64_t>(i) == r.Call(i)");
    }
}

impl RunWasm64TestRunWasmLiftoffI64UConvertI32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_I32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64UConvertI32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_I32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64UConvertI32TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertI32Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertI32Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertI32Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertI32Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertI32Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertI32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_I32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64UConvertI32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64UConvertI32TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64UConvertI32Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64UConvertI32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64UConvertI32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64UConvertI32TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertI32Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertI32Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertI32Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertI32Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertI32Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertI32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_I32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64UConvertI32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64UConvertI32TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64UConvertI32Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64UConvertI32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64UConvertI32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64PopcntTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64PopcntTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_popcnt(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_POPCNT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_popcnt_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_POPCNT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64PopcntTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Popcnt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    566,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                566,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                566,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64PopcntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64PopcntTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64PopcntTest>::new_run_wasm64_test_run_wasm_liftoff_i64_popcnt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64PopcntTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64PopcntTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_popcnt(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_POPCNT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_popcnt_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_POPCNT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64PopcntTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Popcnt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    566,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                566,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                566,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64PopcntTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64PopcntTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64PopcntTest>::new_run_wasm64_test_run_wasm_turbofan_i64_popcnt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_popcnt(execution_tier: TestExecutionTier) {
    let mut values: [RunWasmI64PopcntStruct; 5] = [
        RunWasmI64PopcntStruct { expected: 64, input: 0xFFFFFFFFFFFFFFFF },
        RunWasmI64PopcntStruct { expected: 0, input: 0 },
        RunWasmI64PopcntStruct { expected: 2, input: 0x0000080000008000 },
        RunWasmI64PopcntStruct { expected: 26, input: 0x1123456782345678 },
        RunWasmI64PopcntStruct { expected: 38, input: 0xFFEDCBA09EDCBA09 },
    ];
    rt::object!(r = WasmRunner::<isize, usize>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_I64_POPCNT as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let mut i: usize = 0;
    while i < arraysize!(values) {
        let _cmp = cmp_eq_impl_isize_isize(
            (*(&raw mut values as *mut RunWasmI64PopcntStruct).add(i)).expected,
            CommonWasmRunner::<isize, usize>::call_4(
                r as *mut CommonWasmRunner<isize, usize>,
                (*(&raw mut values as *mut RunWasmI64PopcntStruct).add(i)).input,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"values[i].expected == r.Call(values[i].input)");
        i += 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmI64PopcntStruct {
    pub expected: isize,
    pub input: usize,
}

impl RunWasm64TestRunWasmLiftoffI64PopcntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_POPCNT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64PopcntTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_POPCNT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64PopcntTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64PopcntTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64PopcntTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64PopcntTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64PopcntTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64PopcntTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64PopcntTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_POPCNT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64PopcntTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64PopcntTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64PopcntTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64PopcntTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64PopcntTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64PopcntTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64PopcntTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64PopcntTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64PopcntTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64PopcntTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64PopcntTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64PopcntTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_POPCNT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64PopcntTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64PopcntTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64PopcntTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64PopcntTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64PopcntTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffF32SConvertI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffF32SConvertI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f32_s_convert_i64(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F32_S_CONVERT_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_f32_s_convert_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F32_S_CONVERT_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffF32SConvertI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F32SConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    583,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                583,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                583,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffF32SConvertI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffF32SConvertI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffF32SConvertI64Test>::new_run_wasm64_test_run_wasm_liftoff_f32_s_convert_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanF32SConvertI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanF32SConvertI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f32_s_convert_i64(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F32_S_CONVERT_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_f32_s_convert_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F32_S_CONVERT_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanF32SConvertI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F32SConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    583,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                583,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                583,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanF32SConvertI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanF32SConvertI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanF32SConvertI64Test>::new_run_wasm64_test_run_wasm_turbofan_f32_s_convert_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f32_s_convert_i64(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<f32, isize>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_F32_S_CONVERT_I64 as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        check_float_eq!(
            i as f32,
            CommonWasmRunner::<f32, isize>::call_3(r as *mut CommonWasmRunner<f32, isize>, i),
            c"FloatWrapper(static_cast<float>(i)) == FloatWrapper(r.Call(i))"
        );
    }
}

impl RunWasm64TestRunWasmLiftoffF32SConvertI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F32_S_CONVERT_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanF32SConvertI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F32_S_CONVERT_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffF32SConvertI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF32SConvertI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF32SConvertI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF32SConvertI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF32SConvertI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF32SConvertI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF32SConvertI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F32_S_CONVERT_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffF32SConvertI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffF32SConvertI64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffF32SConvertI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffF32SConvertI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffF32SConvertI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanF32SConvertI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF32SConvertI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF32SConvertI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF32SConvertI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF32SConvertI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF32SConvertI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF32SConvertI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F32_S_CONVERT_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanF32SConvertI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanF32SConvertI64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanF32SConvertI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanF32SConvertI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanF32SConvertI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffF32UConvertI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffF32UConvertI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f32_u_convert_i64(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F32_U_CONVERT_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_f32_u_convert_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F32_U_CONVERT_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffF32UConvertI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F32UConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    589,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                589,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                589,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffF32UConvertI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffF32UConvertI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffF32UConvertI64Test>::new_run_wasm64_test_run_wasm_liftoff_f32_u_convert_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanF32UConvertI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanF32UConvertI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f32_u_convert_i64(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F32_U_CONVERT_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_f32_u_convert_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F32_U_CONVERT_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanF32UConvertI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F32UConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    589,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                589,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                589,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanF32UConvertI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanF32UConvertI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanF32UConvertI64Test>::new_run_wasm64_test_run_wasm_turbofan_f32_u_convert_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f32_u_convert_i64(execution_tier: TestExecutionTier) {
    let mut values: [RunWasmF32UConvertI64Struct; 78] = [
        RunWasmF32UConvertI64Struct { input: 0, expected: 0 },
        RunWasmF32UConvertI64Struct { input: 1, expected: 0x3F800000 },
        RunWasmF32UConvertI64Struct { input: 0xFFFFFFFF, expected: 0x4F800000 },
        RunWasmF32UConvertI64Struct { input: 0x1B09788B, expected: 0x4DD84BC4 },
        RunWasmF32UConvertI64Struct { input: 0x4C5FCE8, expected: 0x4C98BF9D },
        RunWasmF32UConvertI64Struct { input: 0xCC0DE5BF, expected: 0x4F4C0DE6 },
        RunWasmF32UConvertI64Struct { input: 2, expected: 0x40000000 },
        RunWasmF32UConvertI64Struct { input: 3, expected: 0x40400000 },
        RunWasmF32UConvertI64Struct { input: 4, expected: 0x40800000 },
        RunWasmF32UConvertI64Struct { input: 5, expected: 0x40A00000 },
        RunWasmF32UConvertI64Struct { input: 8, expected: 0x41000000 },
        RunWasmF32UConvertI64Struct { input: 9, expected: 0x41100000 },
        RunWasmF32UConvertI64Struct { input: 0xFFFFFFFFFFFFFFFF, expected: 0x5F800000 },
        RunWasmF32UConvertI64Struct { input: 0xFFFFFFFFFFFFFFFE, expected: 0x5F800000 },
        RunWasmF32UConvertI64Struct { input: 0xFFFFFFFFFFFFFFFD, expected: 0x5F800000 },
        RunWasmF32UConvertI64Struct { input: 0, expected: 0 },
        RunWasmF32UConvertI64Struct { input: 0x100000000, expected: 0x4F800000 },
        RunWasmF32UConvertI64Struct { input: 0xFFFFFFFF00000000, expected: 0x5F800000 },
        RunWasmF32UConvertI64Struct { input: 0x1B09788B00000000, expected: 0x5DD84BC4 },
        RunWasmF32UConvertI64Struct { input: 0x4C5FCE800000000, expected: 0x5C98BF9D },
        RunWasmF32UConvertI64Struct { input: 0xCC0DE5BF00000000, expected: 0x5F4C0DE6 },
        RunWasmF32UConvertI64Struct { input: 0x200000000, expected: 0x50000000 },
        RunWasmF32UConvertI64Struct { input: 0x300000000, expected: 0x50400000 },
        RunWasmF32UConvertI64Struct { input: 0x400000000, expected: 0x50800000 },
        RunWasmF32UConvertI64Struct { input: 0x500000000, expected: 0x50A00000 },
        RunWasmF32UConvertI64Struct { input: 0x800000000, expected: 0x51000000 },
        RunWasmF32UConvertI64Struct { input: 0x900000000, expected: 0x51100000 },
        RunWasmF32UConvertI64Struct { input: 0x273A798E187937A3, expected: 0x5E1CE9E6 },
        RunWasmF32UConvertI64Struct { input: 0xECE3AF835495A16B, expected: 0x5F6CE3B0 },
        RunWasmF32UConvertI64Struct { input: 0xB668ECC11223344, expected: 0x5D3668ED },
        RunWasmF32UConvertI64Struct { input: 0x9E, expected: 0x431E0000 },
        RunWasmF32UConvertI64Struct { input: 0x43, expected: 0x42860000 },
        RunWasmF32UConvertI64Struct { input: 0xAF73, expected: 0x472F7300 },
        RunWasmF32UConvertI64Struct { input: 0x116B, expected: 0x458B5800 },
        RunWasmF32UConvertI64Struct { input: 0x658ECC, expected: 0x4ACB1D98 },
        RunWasmF32UConvertI64Struct { input: 0x2B3B4C, expected: 0x4A2CED30 },
        RunWasmF32UConvertI64Struct { input: 0x88776655, expected: 0x4F087766 },
        RunWasmF32UConvertI64Struct { input: 0x70000000, expected: 0x4EE00000 },
        RunWasmF32UConvertI64Struct { input: 0x7200000, expected: 0x4CE40000 },
        RunWasmF32UConvertI64Struct { input: 0x7FFFFFFF, expected: 0x4F000000 },
        RunWasmF32UConvertI64Struct { input: 0x56123761, expected: 0x4EAC246F },
        RunWasmF32UConvertI64Struct { input: 0x7FFFFF00, expected: 0x4EFFFFFE },
        RunWasmF32UConvertI64Struct { input: 0x761C4761EEEEEEEE, expected: 0x5EEC388F },
        RunWasmF32UConvertI64Struct { input: 0x80000000EEEEEEEE, expected: 0x5F000000 },
        RunWasmF32UConvertI64Struct { input: 0x88888888DDDDDDDD, expected: 0x5F088889 },
        RunWasmF32UConvertI64Struct { input: 0xA0000000DDDDDDDD, expected: 0x5F200000 },
        RunWasmF32UConvertI64Struct { input: 0xDDDDDDDDAAAAAAAA, expected: 0x5F5DDDDE },
        RunWasmF32UConvertI64Struct { input: 0xE0000000AAAAAAAA, expected: 0x5F600000 },
        RunWasmF32UConvertI64Struct { input: 0xEEEEEEEEEEEEEEEE, expected: 0x5F6EEEEF },
        RunWasmF32UConvertI64Struct { input: 0xFFFFFFFDEEEEEEEE, expected: 0x5F800000 },
        RunWasmF32UConvertI64Struct { input: 0xF0000000DDDDDDDD, expected: 0x5F700000 },
        RunWasmF32UConvertI64Struct { input: 0x7FFFFFDDDDDDDD, expected: 0x5B000000 },
        RunWasmF32UConvertI64Struct { input: 0x3FFFFFAAAAAAAA, expected: 0x5A7FFFFF },
        RunWasmF32UConvertI64Struct { input: 0x1FFFFFAAAAAAAA, expected: 0x59FFFFFD },
        RunWasmF32UConvertI64Struct { input: 0xFFFFF, expected: 0x497FFFF0 },
        RunWasmF32UConvertI64Struct { input: 0x7FFFF, expected: 0x48FFFFE0 },
        RunWasmF32UConvertI64Struct { input: 0x3FFFF, expected: 0x487FFFC0 },
        RunWasmF32UConvertI64Struct { input: 0x1FFFF, expected: 0x47FFFF80 },
        RunWasmF32UConvertI64Struct { input: 0xFFFF, expected: 0x477FFF00 },
        RunWasmF32UConvertI64Struct { input: 0x7FFF, expected: 0x46FFFE00 },
        RunWasmF32UConvertI64Struct { input: 0x3FFF, expected: 0x467FFC00 },
        RunWasmF32UConvertI64Struct { input: 0x1FFF, expected: 0x45FFF800 },
        RunWasmF32UConvertI64Struct { input: 0xFFF, expected: 0x457FF000 },
        RunWasmF32UConvertI64Struct { input: 0x7FF, expected: 0x44FFE000 },
        RunWasmF32UConvertI64Struct { input: 0x3FF, expected: 0x447FC000 },
        RunWasmF32UConvertI64Struct { input: 0x1FF, expected: 0x43FF8000 },
        RunWasmF32UConvertI64Struct { input: 0x3FFFFFFFFFFF, expected: 0x56800000 },
        RunWasmF32UConvertI64Struct { input: 0x1FFFFFFFFFFF, expected: 0x56000000 },
        RunWasmF32UConvertI64Struct { input: 0xFFFFFFFFFFF, expected: 0x55800000 },
        RunWasmF32UConvertI64Struct { input: 0x7FFFFFFFFFF, expected: 0x55000000 },
        RunWasmF32UConvertI64Struct { input: 0x3FFFFFFFFFF, expected: 0x54800000 },
        RunWasmF32UConvertI64Struct { input: 0x1FFFFFFFFFF, expected: 0x54000000 },
        RunWasmF32UConvertI64Struct { input: 0x8000008000000000, expected: 0x5F000000 },
        RunWasmF32UConvertI64Struct { input: 0x8000008000000001, expected: 0x5F000001 },
        RunWasmF32UConvertI64Struct { input: 0x8000000000000400, expected: 0x5F000000 },
        RunWasmF32UConvertI64Struct { input: 0x8000000000000401, expected: 0x5F000000 },
        RunWasmF32UConvertI64Struct { input: 0x20000020000001, expected: 0x5a000001 },
        RunWasmF32UConvertI64Struct { input: 0xFFFFFe8000000001, expected: 0x5f7FFFFF },
    ];
    rt::object!(r = WasmRunner::<f32, usize>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_F32_U_CONVERT_I64 as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let mut i: usize = 0;
    while i < arraysize!(values) {
        let _cmp = cmp_eq_impl_f32(
            bit_cast::<u32, f32>(&raw const (*(&raw mut values as *mut RunWasmF32UConvertI64Struct).add(i)).expected),
            CommonWasmRunner::<f32, usize>::call_3(
                r as *mut CommonWasmRunner<f32, usize>,
                (*(&raw mut values as *mut RunWasmF32UConvertI64Struct).add(i)).input,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"base::bit_cast<float>(values[i].expected) == r.Call(values[i].input)");
        i += 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF32UConvertI64Struct {
    pub input: usize,
    pub expected: u32,
}

impl RunWasm64TestRunWasmLiftoffF32UConvertI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F32_U_CONVERT_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanF32UConvertI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F32_U_CONVERT_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffF32UConvertI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF32UConvertI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF32UConvertI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF32UConvertI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF32UConvertI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF32UConvertI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF32UConvertI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F32_U_CONVERT_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffF32UConvertI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffF32UConvertI64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffF32UConvertI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffF32UConvertI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffF32UConvertI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanF32UConvertI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF32UConvertI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF32UConvertI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF32UConvertI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF32UConvertI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF32UConvertI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF32UConvertI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F32_U_CONVERT_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanF32UConvertI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanF32UConvertI64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanF32UConvertI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanF32UConvertI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanF32UConvertI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffF64SConvertI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffF64SConvertI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f64_s_convert_i64(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F64_S_CONVERT_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_f64_s_convert_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F64_S_CONVERT_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffF64SConvertI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F64SConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    679,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                679,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                679,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffF64SConvertI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffF64SConvertI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffF64SConvertI64Test>::new_run_wasm64_test_run_wasm_liftoff_f64_s_convert_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanF64SConvertI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanF64SConvertI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f64_s_convert_i64(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F64_S_CONVERT_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_f64_s_convert_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F64_S_CONVERT_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanF64SConvertI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F64SConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    679,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                679,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                679,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanF64SConvertI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanF64SConvertI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanF64SConvertI64Test>::new_run_wasm64_test_run_wasm_turbofan_f64_s_convert_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f64_s_convert_i64(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<f64, isize>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_F64_S_CONVERT_I64 as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        check_double_eq!(
            i as f64,
            CommonWasmRunner::<f64, isize>::call_2(r as *mut CommonWasmRunner<f64, isize>, i),
            c"DoubleWrapper(static_cast<double>(i)) == DoubleWrapper(r.Call(i))"
        );
    }
}

impl RunWasm64TestRunWasmLiftoffF64SConvertI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F64_S_CONVERT_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanF64SConvertI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F64_S_CONVERT_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffF64SConvertI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64SConvertI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64SConvertI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64SConvertI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64SConvertI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64SConvertI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64SConvertI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F64_S_CONVERT_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffF64SConvertI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffF64SConvertI64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffF64SConvertI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffF64SConvertI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffF64SConvertI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanF64SConvertI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64SConvertI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64SConvertI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64SConvertI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64SConvertI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64SConvertI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64SConvertI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F64_S_CONVERT_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanF64SConvertI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanF64SConvertI64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanF64SConvertI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanF64SConvertI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanF64SConvertI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffF64UConvertI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffF64UConvertI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f64_u_convert_i64(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F64_U_CONVERT_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_f64_u_convert_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F64_U_CONVERT_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffF64UConvertI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F64UConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    685,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                685,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                685,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffF64UConvertI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffF64UConvertI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffF64UConvertI64Test>::new_run_wasm64_test_run_wasm_liftoff_f64_u_convert_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanF64UConvertI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanF64UConvertI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f64_u_convert_i64(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F64_U_CONVERT_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_f64_u_convert_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F64_U_CONVERT_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanF64UConvertI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F64UConvertI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    685,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                685,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                685,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanF64UConvertI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanF64UConvertI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanF64UConvertI64Test>::new_run_wasm64_test_run_wasm_turbofan_f64_u_convert_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f64_u_convert_i64(execution_tier: TestExecutionTier) {
    let mut values: [RunWasmF64UConvertI64Struct; 75] = [
        RunWasmF64UConvertI64Struct { input: 0, expected: 0 },
        RunWasmF64UConvertI64Struct { input: 1, expected: 0x3FF0000000000000 },
        RunWasmF64UConvertI64Struct { input: 0xFFFFFFFF, expected: 0x41EFFFFFFFE00000 },
        RunWasmF64UConvertI64Struct { input: 0x1B09788B, expected: 0x41BB09788B000000 },
        RunWasmF64UConvertI64Struct { input: 0x4C5FCE8, expected: 0x419317F3A0000000 },
        RunWasmF64UConvertI64Struct { input: 0xCC0DE5BF, expected: 0x41E981BCB7E00000 },
        RunWasmF64UConvertI64Struct { input: 2, expected: 0x4000000000000000 },
        RunWasmF64UConvertI64Struct { input: 3, expected: 0x4008000000000000 },
        RunWasmF64UConvertI64Struct { input: 4, expected: 0x4010000000000000 },
        RunWasmF64UConvertI64Struct { input: 5, expected: 0x4014000000000000 },
        RunWasmF64UConvertI64Struct { input: 8, expected: 0x4020000000000000 },
        RunWasmF64UConvertI64Struct { input: 9, expected: 0x4022000000000000 },
        RunWasmF64UConvertI64Struct { input: 0xFFFFFFFFFFFFFFFF, expected: 0x43F0000000000000 },
        RunWasmF64UConvertI64Struct { input: 0xFFFFFFFFFFFFFFFE, expected: 0x43F0000000000000 },
        RunWasmF64UConvertI64Struct { input: 0xFFFFFFFFFFFFFFFD, expected: 0x43F0000000000000 },
        RunWasmF64UConvertI64Struct { input: 0x100000000, expected: 0x41F0000000000000 },
        RunWasmF64UConvertI64Struct { input: 0xFFFFFFFF00000000, expected: 0x43EFFFFFFFE00000 },
        RunWasmF64UConvertI64Struct { input: 0x1B09788B00000000, expected: 0x43BB09788B000000 },
        RunWasmF64UConvertI64Struct { input: 0x4C5FCE800000000, expected: 0x439317F3A0000000 },
        RunWasmF64UConvertI64Struct { input: 0xCC0DE5BF00000000, expected: 0x43E981BCB7E00000 },
        RunWasmF64UConvertI64Struct { input: 0x200000000, expected: 0x4200000000000000 },
        RunWasmF64UConvertI64Struct { input: 0x300000000, expected: 0x4208000000000000 },
        RunWasmF64UConvertI64Struct { input: 0x400000000, expected: 0x4210000000000000 },
        RunWasmF64UConvertI64Struct { input: 0x500000000, expected: 0x4214000000000000 },
        RunWasmF64UConvertI64Struct { input: 0x800000000, expected: 0x4220000000000000 },
        RunWasmF64UConvertI64Struct { input: 0x900000000, expected: 0x4222000000000000 },
        RunWasmF64UConvertI64Struct { input: 0x273A798E187937A3, expected: 0x43C39D3CC70C3C9C },
        RunWasmF64UConvertI64Struct { input: 0xECE3AF835495A16B, expected: 0x43ED9C75F06A92B4 },
        RunWasmF64UConvertI64Struct { input: 0xB668ECC11223344, expected: 0x43A6CD1D98224467 },
        RunWasmF64UConvertI64Struct { input: 0x9E, expected: 0x4063C00000000000 },
        RunWasmF64UConvertI64Struct { input: 0x43, expected: 0x4050C00000000000 },
        RunWasmF64UConvertI64Struct { input: 0xAF73, expected: 0x40E5EE6000000000 },
        RunWasmF64UConvertI64Struct { input: 0x116B, expected: 0x40B16B0000000000 },
        RunWasmF64UConvertI64Struct { input: 0x658ECC, expected: 0x415963B300000000 },
        RunWasmF64UConvertI64Struct { input: 0x2B3B4C, expected: 0x41459DA600000000 },
        RunWasmF64UConvertI64Struct { input: 0x88776655, expected: 0x41E10EECCAA00000 },
        RunWasmF64UConvertI64Struct { input: 0x70000000, expected: 0x41DC000000000000 },
        RunWasmF64UConvertI64Struct { input: 0x7200000, expected: 0x419C800000000000 },
        RunWasmF64UConvertI64Struct { input: 0x7FFFFFFF, expected: 0x41DFFFFFFFC00000 },
        RunWasmF64UConvertI64Struct { input: 0x56123761, expected: 0x41D5848DD8400000 },
        RunWasmF64UConvertI64Struct { input: 0x7FFFFF00, expected: 0x41DFFFFFC0000000 },
        RunWasmF64UConvertI64Struct { input: 0x761C4761EEEEEEEE, expected: 0x43DD8711D87BBBBC },
        RunWasmF64UConvertI64Struct { input: 0x80000000EEEEEEEE, expected: 0x43E00000001DDDDE },
        RunWasmF64UConvertI64Struct { input: 0x88888888DDDDDDDD, expected: 0x43E11111111BBBBC },
        RunWasmF64UConvertI64Struct { input: 0xA0000000DDDDDDDD, expected: 0x43E40000001BBBBC },
        RunWasmF64UConvertI64Struct { input: 0xDDDDDDDDAAAAAAAA, expected: 0x43EBBBBBBBB55555 },
        RunWasmF64UConvertI64Struct { input: 0xE0000000AAAAAAAA, expected: 0x43EC000000155555 },
        RunWasmF64UConvertI64Struct { input: 0xEEEEEEEEEEEEEEEE, expected: 0x43EDDDDDDDDDDDDE },
        RunWasmF64UConvertI64Struct { input: 0xFFFFFFFDEEEEEEEE, expected: 0x43EFFFFFFFBDDDDE },
        RunWasmF64UConvertI64Struct { input: 0xF0000000DDDDDDDD, expected: 0x43EE0000001BBBBC },
        RunWasmF64UConvertI64Struct { input: 0x7FFFFFDDDDDDDD, expected: 0x435FFFFFF7777777 },
        RunWasmF64UConvertI64Struct { input: 0x3FFFFFAAAAAAAA, expected: 0x434FFFFFD5555555 },
        RunWasmF64UConvertI64Struct { input: 0x1FFFFFAAAAAAAA, expected: 0x433FFFFFAAAAAAAA },
        RunWasmF64UConvertI64Struct { input: 0xFFFFF, expected: 0x412FFFFE00000000 },
        RunWasmF64UConvertI64Struct { input: 0x7FFFF, expected: 0x411FFFFC00000000 },
        RunWasmF64UConvertI64Struct { input: 0x3FFFF, expected: 0x410FFFF800000000 },
        RunWasmF64UConvertI64Struct { input: 0x1FFFF, expected: 0x40FFFFF000000000 },
        RunWasmF64UConvertI64Struct { input: 0xFFFF, expected: 0x40EFFFE000000000 },
        RunWasmF64UConvertI64Struct { input: 0x7FFF, expected: 0x40DFFFC000000000 },
        RunWasmF64UConvertI64Struct { input: 0x3FFF, expected: 0x40CFFF8000000000 },
        RunWasmF64UConvertI64Struct { input: 0x1FFF, expected: 0x40BFFF0000000000 },
        RunWasmF64UConvertI64Struct { input: 0xFFF, expected: 0x40AFFE0000000000 },
        RunWasmF64UConvertI64Struct { input: 0x7FF, expected: 0x409FFC0000000000 },
        RunWasmF64UConvertI64Struct { input: 0x3FF, expected: 0x408FF80000000000 },
        RunWasmF64UConvertI64Struct { input: 0x1FF, expected: 0x407FF00000000000 },
        RunWasmF64UConvertI64Struct { input: 0x3FFFFFFFFFFF, expected: 0x42CFFFFFFFFFFF80 },
        RunWasmF64UConvertI64Struct { input: 0x1FFFFFFFFFFF, expected: 0x42BFFFFFFFFFFF00 },
        RunWasmF64UConvertI64Struct { input: 0xFFFFFFFFFFF, expected: 0x42AFFFFFFFFFFE00 },
        RunWasmF64UConvertI64Struct { input: 0x7FFFFFFFFFF, expected: 0x429FFFFFFFFFFC00 },
        RunWasmF64UConvertI64Struct { input: 0x3FFFFFFFFFF, expected: 0x428FFFFFFFFFF800 },
        RunWasmF64UConvertI64Struct { input: 0x1FFFFFFFFFF, expected: 0x427FFFFFFFFFF000 },
        RunWasmF64UConvertI64Struct { input: 0x8000008000000000, expected: 0x43E0000010000000 },
        RunWasmF64UConvertI64Struct { input: 0x8000008000000001, expected: 0x43E0000010000000 },
        RunWasmF64UConvertI64Struct { input: 0x8000000000000400, expected: 0x43E0000000000000 },
        RunWasmF64UConvertI64Struct { input: 0x8000000000000401, expected: 0x43E0000000000001 },
    ];
    rt::object!(r = WasmRunner::<f64, usize>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_F64_U_CONVERT_I64 as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let mut i: usize = 0;
    while i < arraysize!(values) {
        let _cmp = cmp_eq_impl_f64(
            bit_cast::<usize, f64>(&raw const (*(&raw mut values as *mut RunWasmF64UConvertI64Struct).add(i)).expected),
            CommonWasmRunner::<f64, usize>::call_2(
                r as *mut CommonWasmRunner<f64, usize>,
                (*(&raw mut values as *mut RunWasmF64UConvertI64Struct).add(i)).input,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"base::bit_cast<double>(values[i].expected) == r.Call(values[i].input)");
        i += 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmF64UConvertI64Struct {
    pub input: usize,
    pub expected: usize,
}

impl RunWasm64TestRunWasmLiftoffF64UConvertI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F64_U_CONVERT_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanF64UConvertI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F64_U_CONVERT_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffF64UConvertI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64UConvertI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64UConvertI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64UConvertI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64UConvertI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64UConvertI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64UConvertI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F64_U_CONVERT_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffF64UConvertI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffF64UConvertI64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffF64UConvertI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffF64UConvertI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffF64UConvertI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanF64UConvertI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64UConvertI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64UConvertI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64UConvertI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64UConvertI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64UConvertI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64UConvertI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F64_U_CONVERT_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanF64UConvertI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanF64UConvertI64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanF64UConvertI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanF64UConvertI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanF64UConvertI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SConvertF32Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64SConvertF32Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_convert_f32(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_F32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_s_convert_f32_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_F32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64SConvertF32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64SConvertF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    772,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                772,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                772,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64SConvertF32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64SConvertF32Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64SConvertF32Test>::new_run_wasm64_test_run_wasm_liftoff_i64_s_convert_f32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SConvertF32Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64SConvertF32Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_convert_f32(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_F32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_s_convert_f32_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_F32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64SConvertF32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64SConvertF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    772,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                772,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                772,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64SConvertF32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64SConvertF32Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64SConvertF32Test>::new_run_wasm64_test_run_wasm_turbofan_i64_s_convert_f32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_s_convert_f32(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<isize, f32>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_I64_S_CONVERT_F32 as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let range = ValueHelper::float32_vector();
    for i in rt::values(range.begin(), range.end()) {
        if is_value_in_range_for_numeric_type::<
            f32,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<isize, f32>,
            0,
            DstRangeRelationToSrcRangeImpl<isize, f32>,
        >(i)
        {
            let _cmp = cmp_eq_impl_isize_isize(
                rt::f32_to_isize(i),
                CommonWasmRunner::<isize, f32>::call_4(r as *mut CommonWasmRunner<isize, f32>, i),
            );
            rt::check!(_cmp, v8_fatal, c"static_cast<int64_t>(i) == r.Call(i)");
        } else {
            check_trap64!(
                &CommonWasmRunner::<isize, f32>::call_4(r as *mut CommonWasmRunner<isize, f32>, i),
                c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i))) & 0xFFFFFFFFFFFFFFFF"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64SConvertF32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_F32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64SConvertF32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_F32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SConvertF32TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertF32Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertF32Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertF32Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertF32Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertF32Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertF32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_F32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64SConvertF32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64SConvertF32TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64SConvertF32Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64SConvertF32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64SConvertF32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SConvertF32TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertF32Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertF32Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertF32Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertF32Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertF32Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertF32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_F32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64SConvertF32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64SConvertF32TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64SConvertF32Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64SConvertF32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64SConvertF32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SConvertSatF32Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64SConvertSatF32Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_convert_sat_f32(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_SAT_F32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_s_convert_sat_f32_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_SAT_F32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64SConvertSatF32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64SConvertSatF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    785,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                785,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                785,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64SConvertSatF32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64SConvertSatF32Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64SConvertSatF32Test>::new_run_wasm64_test_run_wasm_liftoff_i64_s_convert_sat_f32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SConvertSatF32Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64SConvertSatF32Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_convert_sat_f32(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_SAT_F32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_s_convert_sat_f32_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_SAT_F32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64SConvertSatF32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64SConvertSatF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    785,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                785,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                785,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64SConvertSatF32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64SConvertSatF32Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64SConvertSatF32Test>::new_run_wasm64_test_run_wasm_turbofan_i64_s_convert_sat_f32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_s_convert_sat_f32(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<isize, f32>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, NUMERIC_PREFIX as u8, EXPR_I64_S_CONVERT_SAT_F32 as u8]
                as *const [u8; 4] as *const u8,
            __size: 4,
        },
    );
    let range = ValueHelper::float32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected: isize = if is_value_in_range_for_numeric_type::<
            f32,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<isize, f32>,
            0,
            DstRangeRelationToSrcRangeImpl<isize, f32>,
        >(i)
        {
            rt::f32_to_isize(i)
        } else if isnan(i) {
            0
        } else if (i as f64) < 0.0 {
            isize::MIN
        } else {
            isize::MAX
        };
        let found = CommonWasmRunner::<isize, f32>::call_4(r as *mut CommonWasmRunner<isize, f32>, i);
        let _cmp = cmp_eq_impl_isize_isize(expected, found);
        rt::check!(_cmp, v8_fatal, c"expected == found");
    }
}

impl RunWasm64TestRunWasmLiftoffI64SConvertSatF32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_SAT_F32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64SConvertSatF32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_SAT_F32_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SConvertSatF32TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertSatF32Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertSatF32Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertSatF32Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertSatF32Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertSatF32Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertSatF32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_SAT_F32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64SConvertSatF32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64SConvertSatF32TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64SConvertSatF32Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64SConvertSatF32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64SConvertSatF32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SConvertSatF32TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertSatF32Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertSatF32Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertSatF32Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertSatF32Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertSatF32Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertSatF32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_SAT_F32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64SConvertSatF32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64SConvertSatF32TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64SConvertSatF32Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64SConvertSatF32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64SConvertSatF32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SConvertF64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64SConvertF64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_convert_f64(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_F64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_s_convert_f64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_F64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64SConvertF64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64SConvertF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    804,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                804,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                804,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64SConvertF64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64SConvertF64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64SConvertF64Test>::new_run_wasm64_test_run_wasm_liftoff_i64_s_convert_f64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SConvertF64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64SConvertF64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_convert_f64(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_F64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_s_convert_f64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_F64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64SConvertF64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64SConvertF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    804,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                804,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                804,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64SConvertF64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64SConvertF64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64SConvertF64Test>::new_run_wasm64_test_run_wasm_turbofan_i64_s_convert_f64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_s_convert_f64(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<isize, f64>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_I64_S_CONVERT_F64 as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let range = ValueHelper::float64_vector();
    for i in rt::values(range.begin(), range.end()) {
        if is_value_in_range_for_numeric_type::<
            f64,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<isize, f64>,
            0,
            DstRangeRelationToSrcRangeImpl<isize, f64>,
        >(i)
        {
            let _cmp = cmp_eq_impl_isize_isize(
                rt::f64_to_isize(i),
                CommonWasmRunner::<isize, f64>::call_4(r as *mut CommonWasmRunner<isize, f64>, i),
            );
            rt::check!(_cmp, v8_fatal, c"static_cast<int64_t>(i) == r.Call(i)");
        } else {
            check_trap64!(
                &CommonWasmRunner::<isize, f64>::call_4(r as *mut CommonWasmRunner<isize, f64>, i),
                c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i))) & 0xFFFFFFFFFFFFFFFF"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64SConvertF64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_F64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64SConvertF64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_F64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SConvertF64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertF64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertF64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertF64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertF64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertF64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertF64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_F64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64SConvertF64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64SConvertF64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64SConvertF64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64SConvertF64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64SConvertF64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SConvertF64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertF64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertF64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertF64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertF64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertF64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertF64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_F64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64SConvertF64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64SConvertF64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64SConvertF64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64SConvertF64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64SConvertF64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SConvertSatF64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64SConvertSatF64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_convert_sat_f64(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_SAT_F64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_s_convert_sat_f64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_SAT_F64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64SConvertSatF64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64SConvertSatF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    817,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                817,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                817,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64SConvertSatF64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64SConvertSatF64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64SConvertSatF64Test>::new_run_wasm64_test_run_wasm_liftoff_i64_s_convert_sat_f64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SConvertSatF64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64SConvertSatF64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_s_convert_sat_f64(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_SAT_F64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_s_convert_sat_f64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_SAT_F64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64SConvertSatF64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64SConvertSatF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    817,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                817,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                817,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64SConvertSatF64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64SConvertSatF64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64SConvertSatF64Test>::new_run_wasm64_test_run_wasm_turbofan_i64_s_convert_sat_f64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_s_convert_sat_f64(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<isize, f64>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, NUMERIC_PREFIX as u8, EXPR_I64_S_CONVERT_SAT_F64 as u8]
                as *const [u8; 4] as *const u8,
            __size: 4,
        },
    );
    let range = ValueHelper::float64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected: isize = if is_value_in_range_for_numeric_type::<
            f64,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<isize, f64>,
            0,
            DstRangeRelationToSrcRangeImpl<isize, f64>,
        >(i)
        {
            rt::f64_to_isize(i)
        } else if isnan_f64(i) {
            0
        } else if i < 0.0 {
            isize::MIN
        } else {
            isize::MAX
        };
        let found = CommonWasmRunner::<isize, f64>::call_4(r as *mut CommonWasmRunner<isize, f64>, i);
        let _cmp = cmp_eq_impl_isize_isize(expected, found);
        rt::check!(_cmp, v8_fatal, c"expected == found");
    }
}

impl RunWasm64TestRunWasmLiftoffI64SConvertSatF64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_SAT_F64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64SConvertSatF64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_SAT_F64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64SConvertSatF64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertSatF64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertSatF64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertSatF64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertSatF64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertSatF64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64SConvertSatF64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_S_CONVERT_SAT_F64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64SConvertSatF64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64SConvertSatF64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64SConvertSatF64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64SConvertSatF64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64SConvertSatF64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64SConvertSatF64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertSatF64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertSatF64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertSatF64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertSatF64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertSatF64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64SConvertSatF64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_S_CONVERT_SAT_F64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64SConvertSatF64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64SConvertSatF64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64SConvertSatF64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64SConvertSatF64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64SConvertSatF64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64UConvertF32Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64UConvertF32Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_u_convert_f32(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_F32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_u_convert_f32_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_F32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64UConvertF32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64UConvertF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    836,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                836,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                836,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64UConvertF32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64UConvertF32Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64UConvertF32Test>::new_run_wasm64_test_run_wasm_liftoff_i64_u_convert_f32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64UConvertF32Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64UConvertF32Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_u_convert_f32(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_F32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_u_convert_f32_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_F32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64UConvertF32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64UConvertF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    836,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                836,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                836,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64UConvertF32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64UConvertF32Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64UConvertF32Test>::new_run_wasm64_test_run_wasm_turbofan_i64_u_convert_f32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_u_convert_f32(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<usize, f32>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_I64_U_CONVERT_F32 as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let range = ValueHelper::float32_vector();
    for i in rt::values(range.begin(), range.end()) {
        if i < usize::MAX as f32 && i > -1.0 {
            check_eq_3!(
                rt::f32_to_usize(i),
                CommonWasmRunner::<usize, f32>::call_6(r as *mut CommonWasmRunner<usize, f32>, i),
                c"static_cast<uint64_t>(i) == r.Call(i)"
            );
        } else {
            check_trap64_2!(
                &CommonWasmRunner::<usize, f32>::call_6(r as *mut CommonWasmRunner<usize, f32>, i),
                c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i))) & 0xFFFFFFFFFFFFFFFF"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64UConvertF32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_F32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64UConvertF32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_F32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64UConvertF32TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertF32Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertF32Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertF32Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertF32Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertF32Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertF32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_F32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64UConvertF32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64UConvertF32TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64UConvertF32Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64UConvertF32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64UConvertF32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64UConvertF32TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertF32Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertF32Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertF32Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertF32Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertF32Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertF32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_F32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64UConvertF32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64UConvertF32TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64UConvertF32Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64UConvertF32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64UConvertF32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64UConvertSatF32Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64UConvertSatF32Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_u_convert_sat_f32(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_SAT_F32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_u_convert_sat_f32_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_SAT_F32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64UConvertSatF32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64UConvertSatF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    850,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                850,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                850,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64UConvertSatF32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64UConvertSatF32Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64UConvertSatF32Test>::new_run_wasm64_test_run_wasm_liftoff_i64_u_convert_sat_f32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64UConvertSatF32Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64UConvertSatF32Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_u_convert_sat_f32(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_SAT_F32_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_u_convert_sat_f32_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_SAT_F32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64UConvertSatF32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64UConvertSatF32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    850,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                850,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                850,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64UConvertSatF32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64UConvertSatF32Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64UConvertSatF32Test>::new_run_wasm64_test_run_wasm_turbofan_i64_u_convert_sat_f32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_u_convert_sat_f32(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<isize, f32>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, NUMERIC_PREFIX as u8, EXPR_I64_U_CONVERT_SAT_F32 as u8]
                as *const [u8; 4] as *const u8,
            __size: 4,
        },
    );
    let range = ValueHelper::float32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected: usize = if i < usize::MAX as f32 && i > -1.0 {
            rt::f32_to_usize(i)
        } else if isnan(i) {
            0
        } else if (i as f64) < 0.0 {
            usize::MIN
        } else {
            usize::MAX
        };
        let found = CommonWasmRunner::<isize, f32>::call_4(r as *mut CommonWasmRunner<isize, f32>, i) as usize;
        check_eq_3!(expected, found, c"expected == found");
    }
}

impl RunWasm64TestRunWasmLiftoffI64UConvertSatF32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_SAT_F32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64UConvertSatF32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_SAT_F32_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64UConvertSatF32TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertSatF32Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertSatF32Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertSatF32Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertSatF32Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertSatF32Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertSatF32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_SAT_F32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64UConvertSatF32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64UConvertSatF32TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64UConvertSatF32Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64UConvertSatF32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64UConvertSatF32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64UConvertSatF32TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertSatF32Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertSatF32Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertSatF32Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertSatF32Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertSatF32Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertSatF32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_SAT_F32_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64UConvertSatF32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64UConvertSatF32TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64UConvertSatF32Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64UConvertSatF32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64UConvertSatF32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64UConvertF64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64UConvertF64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_u_convert_f64(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_F64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_u_convert_f64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_F64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64UConvertF64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64UConvertF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                870,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64UConvertF64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64UConvertF64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64UConvertF64Test>::new_run_wasm64_test_run_wasm_liftoff_i64_u_convert_f64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64UConvertF64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64UConvertF64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_u_convert_f64(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_F64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_u_convert_f64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_F64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64UConvertF64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64UConvertF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    870,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                870,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                870,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64UConvertF64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64UConvertF64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64UConvertF64Test>::new_run_wasm64_test_run_wasm_turbofan_i64_u_convert_f64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_u_convert_f64(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<usize, f64>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_I64_U_CONVERT_F64 as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let range = ValueHelper::float64_vector();
    for i in rt::values(range.begin(), range.end()) {
        if i < usize::MAX as f32 as f64 && i > -1.0 {
            check_eq_3!(
                rt::f64_to_usize(i),
                CommonWasmRunner::<usize, f64>::call_6(r as *mut CommonWasmRunner<usize, f64>, i),
                c"static_cast<uint64_t>(i) == r.Call(i)"
            );
        } else {
            check_trap64_2!(
                &CommonWasmRunner::<usize, f64>::call_6(r as *mut CommonWasmRunner<usize, f64>, i),
                c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(i))) & 0xFFFFFFFFFFFFFFFF"
            );
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64UConvertF64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_F64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64UConvertF64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_F64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64UConvertF64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertF64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertF64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertF64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertF64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertF64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertF64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_F64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64UConvertF64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64UConvertF64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64UConvertF64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64UConvertF64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64UConvertF64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64UConvertF64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertF64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertF64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertF64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertF64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertF64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertF64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_F64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64UConvertF64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64UConvertF64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64UConvertF64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64UConvertF64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64UConvertF64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64UConvertSatF64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64UConvertSatF64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_u_convert_sat_f64(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_SAT_F64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_u_convert_sat_f64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_SAT_F64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64UConvertSatF64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64UConvertSatF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    884,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                884,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                884,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64UConvertSatF64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64UConvertSatF64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64UConvertSatF64Test>::new_run_wasm64_test_run_wasm_liftoff_i64_u_convert_sat_f64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64UConvertSatF64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64UConvertSatF64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_u_convert_sat_f64(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_SAT_F64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_u_convert_sat_f64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_SAT_F64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64UConvertSatF64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64UConvertSatF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    884,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                884,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                884,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64UConvertSatF64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64UConvertSatF64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64UConvertSatF64Test>::new_run_wasm64_test_run_wasm_turbofan_i64_u_convert_sat_f64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_u_convert_sat_f64(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<isize, f64>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, NUMERIC_PREFIX as u8, EXPR_I64_U_CONVERT_SAT_F64 as u8]
                as *const [u8; 4] as *const u8,
            __size: 4,
        },
    );
    let range = ValueHelper::float64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected: isize = if i < usize::MAX as f32 as f64 && i > -1.0 {
            rt::f64_to_usize(i) as isize
        } else if isnan_f64(i) {
            0
        } else if i < 0.0 {
            usize::MIN as isize
        } else {
            usize::MAX as isize
        };
        let found = CommonWasmRunner::<isize, f64>::call_4(r as *mut CommonWasmRunner<isize, f64>, i);
        let _cmp = cmp_eq_impl_isize_isize(expected, found);
        rt::check!(_cmp, v8_fatal, c"expected == found");
    }
}

impl RunWasm64TestRunWasmLiftoffI64UConvertSatF64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_SAT_F64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64UConvertSatF64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_SAT_F64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64UConvertSatF64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertSatF64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertSatF64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertSatF64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertSatF64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertSatF64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64UConvertSatF64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_U_CONVERT_SAT_F64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64UConvertSatF64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64UConvertSatF64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64UConvertSatF64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64UConvertSatF64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64UConvertSatF64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64UConvertSatF64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertSatF64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertSatF64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertSatF64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertSatF64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertSatF64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64UConvertSatF64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_U_CONVERT_SAT_F64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64UConvertSatF64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64UConvertSatF64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64UConvertSatF64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64UConvertSatF64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64UConvertSatF64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffCallI64ParameterTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffCallI64ParameterTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_call_i64_parameter(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_CALL_I64_PARAMETER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_call_i64_parameter_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_CALL_I64_PARAMETER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffCallI64ParameterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_CallI64Parameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    904,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                904,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                904,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffCallI64ParameterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffCallI64ParameterTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffCallI64ParameterTest>::new_run_wasm64_test_run_wasm_liftoff_call_i64_parameter_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanCallI64ParameterTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanCallI64ParameterTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_call_i64_parameter(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_CALL_I64_PARAMETER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_call_i64_parameter_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_CALL_I64_PARAMETER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanCallI64ParameterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_CallI64Parameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    904,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                904,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                904,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanCallI64ParameterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanCallI64ParameterTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanCallI64ParameterTest>::new_run_wasm64_test_run_wasm_turbofan_call_i64_parameter_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_call_i64_parameter(execution_tier: TestExecutionTier) {
    rt::local!(param_types, [ValueType; 20]);
    rt::construct_array(param_types as *mut ValueType, rt::len(param_types), |e_1| *e_1 = ValueType::new());
    for i in 0..20i32 {
        *(param_types as *mut ValueType).offset(i as isize) = WASM_I64.to_value_type();
    }
    (*param_types)[3] = WASM_I32.to_value_type();
    (*param_types)[4] = WASM_I32.to_value_type();
    let sig = Signature::<ValueType>::new(1, 19, param_types as *const ValueType);
    for i in 0..19i32 {
        if i == 2 || i == 3 {
            continue;
        }
        rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
        // Build the target function.
        let t =
            WasmRunnerBase::new_function_function_sig(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
        WasmFunctionCompiler::build(
            t,
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_GET as u8, i as u8] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        // Build the calling function.
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I64_CONST as u8,
                    (11 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((0xBCD12340000000Bisize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Bisize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Bisize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Bisize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Bisize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Bisize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Bisize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((0xBCD12340000000Bisize >> 56) & ((1 << 7) - 1)) as u8,
                    EXPR_I64_CONST as u8,
                    (12 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((0xBCD12340000000Cisize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Cisize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Cisize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Cisize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Cisize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Cisize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Cisize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((0xBCD12340000000Cisize >> 56) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_CONST as u8,
                    0xD & (1u8 << 7).wrapping_sub(1),
                    EXPR_I64_CONST as u8,
                    (14 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((0xBCD12340000000Eisize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Eisize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Eisize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Eisize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Eisize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Eisize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Eisize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((0xBCD12340000000Eisize >> 56) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_CONVERT_I64 as u8,
                    EXPR_I64_CONST as u8,
                    (15 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((0xBCD12340000000Fisize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Fisize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Fisize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Fisize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Fisize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Fisize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((0xBCD12340000000Fisize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((0xBCD12340000000Fisize >> 56) & ((1 << 7) - 1)) as u8,
                    EXPR_I64_CONST as u8,
                    (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((-4841049366661693424isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693424isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693424isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693424isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693424isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693424isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693424isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693424isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693424isize >> 63) & ((1 << 7) - 1)) as u8,
                    EXPR_I64_CONST as u8,
                    (17 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((-4841049366661693423isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693423isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693423isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693423isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693423isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693423isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693423isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693423isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693423isize >> 63) & ((1 << 7) - 1)) as u8,
                    EXPR_I64_CONST as u8,
                    (18 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((-4841049366661693422isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693422isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693422isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693422isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693422isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693422isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693422isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693422isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693422isize >> 63) & ((1 << 7) - 1)) as u8,
                    EXPR_I64_CONST as u8,
                    (19 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((-4841049366661693421isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693421isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693421isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693421isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693421isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693421isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693421isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693421isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693421isize >> 63) & ((1 << 7) - 1)) as u8,
                    EXPR_I64_CONST as u8,
                    (20 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((-4841049366661693420isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693420isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693420isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693420isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693420isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693420isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693420isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693420isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693420isize >> 63) & ((1 << 7) - 1)) as u8,
                    EXPR_I64_CONST as u8,
                    (21 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((-4841049366661693419isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693419isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693419isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693419isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693419isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693419isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693419isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693419isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693419isize >> 63) & ((1 << 7) - 1)) as u8,
                    EXPR_I64_CONST as u8,
                    (22 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((-4841049366661693418isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693418isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693418isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693418isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693418isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693418isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693418isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693418isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693418isize >> 63) & ((1 << 7) - 1)) as u8,
                    EXPR_I64_CONST as u8,
                    (23 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((-4841049366661693417isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693417isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693417isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693417isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693417isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693417isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693417isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693417isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693417isize >> 63) & ((1 << 7) - 1)) as u8,
                    EXPR_I64_CONST as u8,
                    (24 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((-4841049366661693416isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693416isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693416isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693416isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693416isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693416isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693416isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693416isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693416isize >> 63) & ((1 << 7) - 1)) as u8,
                    EXPR_I64_CONST as u8,
                    (25 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((-4841049366661693415isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693415isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693415isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693415isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693415isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693415isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693415isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693415isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693415isize >> 63) & ((1 << 7) - 1)) as u8,
                    EXPR_I64_CONST as u8,
                    (26 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((-4841049366661693414isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693414isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693414isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693414isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693414isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693414isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693414isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693414isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693414isize >> 63) & ((1 << 7) - 1)) as u8,
                    EXPR_I64_CONST as u8,
                    (27 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((-4841049366661693413isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693413isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693413isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693413isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693413isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693413isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693413isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693413isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693413isize >> 63) & ((1 << 7) - 1)) as u8,
                    EXPR_I64_CONST as u8,
                    (28 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((-4841049366661693412isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693412isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693412isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693412isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693412isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693412isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693412isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693412isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693412isize >> 63) & ((1 << 7) - 1)) as u8,
                    EXPR_I64_CONST as u8,
                    (29 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((-4841049366661693411isize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693411isize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693411isize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693411isize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693411isize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693411isize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693411isize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((-4841049366661693411isize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((-4841049366661693411isize >> 63) & ((1 << 7) - 1)) as u8,
                    EXPR_CALL_FUNCTION as u8,
                    WasmFunctionCompiler::function_index(t) as u8,
                    EXPR_I32_CONVERT_I64 as u8,
                ] as *const [u8; 200] as *const u8,
                __size: 200,
            },
        );
        check_eq!(i + 0xB, CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>), c"i + 0xB == r.Call()");
    }
}

impl RunWasm64TestRunWasmLiftoffCallI64ParameterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_CALL_I64_PARAMETER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanCallI64ParameterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_CALL_I64_PARAMETER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffCallI64ParameterTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallI64ParameterTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallI64ParameterTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallI64ParameterTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallI64ParameterTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallI64ParameterTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallI64ParameterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_CALL_I64_PARAMETER_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffCallI64ParameterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffCallI64ParameterTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffCallI64ParameterTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffCallI64ParameterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffCallI64ParameterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanCallI64ParameterTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallI64ParameterTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallI64ParameterTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallI64ParameterTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallI64ParameterTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallI64ParameterTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallI64ParameterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_CALL_I64_PARAMETER_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanCallI64ParameterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanCallI64ParameterTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanCallI64ParameterTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanCallI64ParameterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanCallI64ParameterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffCallI64ReturnTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffCallI64ReturnTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_call_i64_return(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_CALL_I64_RETURN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_call_i64_return_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_CALL_I64_RETURN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffCallI64ReturnTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_CallI64Return".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    935,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                935,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                935,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffCallI64ReturnTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffCallI64ReturnTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffCallI64ReturnTest>::new_run_wasm64_test_run_wasm_liftoff_call_i64_return_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanCallI64ReturnTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanCallI64ReturnTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_call_i64_return(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_CALL_I64_RETURN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_call_i64_return_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_CALL_I64_RETURN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanCallI64ReturnTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_CallI64Return".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    935,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                935,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                935,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanCallI64ReturnTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanCallI64ReturnTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanCallI64ReturnTest>::new_run_wasm64_test_run_wasm_turbofan_call_i64_return_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_call_i64_return(execution_tier: TestExecutionTier) {
    let mut return_types = rt::room!([ValueType; 3]); // TODO(rossberg): support more in the future
    rt::construct_array(&raw mut return_types as *mut ValueType, rt::len(&raw const return_types), |e_1| {
        *e_1 = ValueType::new()
    });
    for i in 0..3i32 {
        *(&raw mut return_types as *mut ValueType).offset(i as isize) = WASM_I64.to_value_type();
    }
    return_types[1] = WASM_I32.to_value_type();
    let sig = Signature::<ValueType>::new(2, 1, &raw mut return_types as *const ValueType);
    rt::object!(r = WasmRunner_2::<isize>::construct(execution_tier));
    // Build the target function.
    let t = WasmRunnerBase::new_function_function_sig(r as *mut WasmRunnerBase, &raw const sig, std::ptr::null::<i8>());
    WasmFunctionCompiler::build(
        t,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_I32_CONST as u8,
                (7 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((7i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((7i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((7i32 >> 28) & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 8] as *const u8,
            __size: 8,
        },
    );
    // Build the first calling function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I64_CONST as u8,
                (11 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((0xBCD12340000000Bisize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xBCD12340000000Bisize >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xBCD12340000000Bisize >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xBCD12340000000Bisize >> 28) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xBCD12340000000Bisize >> 35) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xBCD12340000000Bisize >> 42) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xBCD12340000000Bisize >> 49) & ((1 << 7) - 1)) | 0x80) as u8,
                (((0xBCD12340000000Bisize >> 56) & ((1 << 7) - 1)) | 0x80) as u8,
                ((0xBCD12340000000Bisize >> 63) & ((1 << 7) - 1)) as u8,
                EXPR_CALL_FUNCTION as u8,
                WasmFunctionCompiler::function_index(t) as u8,
                EXPR_DROP as u8,
            ] as *const [u8; 14] as *const u8,
            __size: 14,
        },
    );
    let _cmp = cmp_eq_impl_isize_isize(
        0xBCD12340000000B,
        CommonWasmRunner_3::<isize>::call(r as *mut CommonWasmRunner_3<isize>),
    );
    rt::check!(_cmp, v8_fatal, c"0xBCD12340000000B == r.Call()");
}

impl RunWasm64TestRunWasmLiftoffCallI64ReturnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_CALL_I64_RETURN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanCallI64ReturnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_CALL_I64_RETURN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffCallI64ReturnTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallI64ReturnTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallI64ReturnTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallI64ReturnTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallI64ReturnTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallI64ReturnTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallI64ReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_CALL_I64_RETURN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffCallI64ReturnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffCallI64ReturnTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffCallI64ReturnTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffCallI64ReturnTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffCallI64ReturnTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanCallI64ReturnTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallI64ReturnTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallI64ReturnTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallI64ReturnTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallI64ReturnTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallI64ReturnTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallI64ReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_CALL_I64_RETURN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanCallI64ReturnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanCallI64ReturnTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanCallI64ReturnTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanCallI64ReturnTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanCallI64ReturnTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_i64_binop(
    execution_tier: TestExecutionTier,
    opcode: WasmOpcode,
    expected: isize,
    a: isize,
    b: isize,
) {
    {
        rt::object!(r = WasmRunner_2::<isize>::construct(execution_tier));
        // return K op K
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I64_CONST as u8,
                    ((a & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    ((a >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                    EXPR_I64_CONST as u8,
                    ((b & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    ((b >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                    opcode as u8,
                ] as *const [u8; 23] as *const u8,
                __size: 23,
            },
        );
        let _cmp =
            cmp_eq_impl_isize_isize(expected, CommonWasmRunner_3::<isize>::call(r as *mut CommonWasmRunner_3<isize>));
        rt::check!(_cmp, v8_fatal, c"expected == r.Call()");
    }
    {
        rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
        // return a op b
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, opcode as u8] as *const [u8; 5]
                    as *const u8,
                __size: 5,
            },
        );
        let _cmp = cmp_eq_impl_isize_isize(
            expected,
            CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, a, b),
        );
        rt::check!(_cmp, v8_fatal, c"expected == r.Call(a, b)");
    }
}

pub unsafe fn test_i64_cmp(execution_tier: TestExecutionTier, opcode: WasmOpcode, expected: isize, a: isize, b: isize) {
    {
        rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
        // return K op K
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I64_CONST as u8,
                    ((a & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((a >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    ((a >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                    EXPR_I64_CONST as u8,
                    ((b & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((b >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    ((b >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                    opcode as u8,
                ] as *const [u8; 23] as *const u8,
                __size: 23,
            },
        );
        let _cmp = cmp_eq_impl_i32(expected, CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>));
        rt::check!(_cmp, v8_fatal, c"expected == r.Call()");
    }
    {
        rt::object!(r = WasmRunnerIsizeI32::construct(execution_tier));
        // return a op b
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, opcode as u8] as *const [u8; 5]
                    as *const u8,
                __size: 5,
            },
        );
        let _cmp = cmp_eq_impl_i32(expected, CommonWasmRunnerIsizeI32::call(r as *mut CommonWasmRunnerIsizeI32, a, b));
        rt::check!(_cmp, v8_fatal, c"expected == r.Call(a, b)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64BinopsTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64BinopsTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_binops(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_BINOPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_binops_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_BINOPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64BinopsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Binops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    985,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                985,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                985,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64BinopsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64BinopsTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64BinopsTest>::new_run_wasm64_test_run_wasm_liftoff_i64_binops_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64BinopsTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64BinopsTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_binops(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_BINOPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_binops_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_BINOPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64BinopsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Binops".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    985,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                985,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                985,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64BinopsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64BinopsTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64BinopsTest>::new_run_wasm64_test_run_wasm_turbofan_i64_binops_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_binops(execution_tier: TestExecutionTier) {
    test_i64_binop(execution_tier, EXPR_I64_ADD, -5586332274295447011, 0x501B72EBABC26847, 0x625DE9793D8F79D6);
    test_i64_binop(execution_tier, EXPR_I64_SUB, 9001903251710731490, -986316599575183314, 0x7562B6F711991B4C);
    test_i64_binop(execution_tier, EXPR_I64_MUL, -4569547818546064176, 0x231A263C2CBC6451, -1525508720358972464);
    test_i64_binop(execution_tier, EXPR_I64_MUL, -25963122347507043, 0x4DA1FA47C9352B73, -7926755145103166033);
    test_i64_binop(execution_tier, EXPR_I64_MUL, 7640290486138131960, 0x185731ABE8EEA47C, 0x714EC59F1380D4C2);
    test_i64_binop(execution_tier, EXPR_I64_DIV_S, -91517, -7804429147629005152, 0x00004D8F68863948);
    test_i64_binop(execution_tier, EXPR_I64_DIV_U, 149016, -2208110547748911094, 0x0000631BFA72DB8B);
    test_i64_binop(execution_tier, EXPR_I64_REM_S, -664128064149968, -7315898699049040238, 0x0003E0B6B3BE7609);
    test_i64_binop(execution_tier, EXPR_I64_REM_U, 1742040017332765, 0x0CE84708C6258C81, 0x000A6FDE82016697);
    test_i64_binop(execution_tier, EXPR_I64_AND, 2531040582801836054, -5826113009450989034, 0x33B290A91A10D997);
    test_i64_binop(execution_tier, EXPR_I64_IOR, 8556201506536114940, 0x169D9BE7BD3F0A5C, 0x66BCA28D77AF40E8);
    test_i64_binop(execution_tier, EXPR_I64_XOR, -4605655183785456377, -5266360917648570952, 0x76FF4DA6C80688BF);
    test_i64_binop(execution_tier, EXPR_I64_SHL, -7240704056088331264, -1203092301735358466, 9);
    test_i64_binop(execution_tier, EXPR_I64_SHR_U, 12500673744059159, -5646054159792972524, 10);
    test_i64_binop(execution_tier, EXPR_I64_SHR_S, 1725103446999874, 0x3107C791461A112B, 11);
    test_i64_binop(execution_tier, EXPR_I64_ROR, -8960135652432576946, 0x73418D1717E4E83A, 12);
    test_i64_binop(execution_tier, EXPR_I64_ROR, 7617662827409989779, -1441319216776843978, 13);
    test_i64_binop(execution_tier, EXPR_I64_ROL, -2097714064174346012, 0x43938B8DB0B0F230, 14);
    test_i64_binop(execution_tier, EXPR_I64_ROL, 8728493013947314237, -2271236689587527267, 15);
}

impl RunWasm64TestRunWasmLiftoffI64BinopsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_BINOPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64BinopsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_BINOPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64BinopsTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64BinopsTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64BinopsTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64BinopsTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64BinopsTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64BinopsTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64BinopsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_BINOPS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64BinopsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64BinopsTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64BinopsTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64BinopsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64BinopsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64BinopsTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64BinopsTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64BinopsTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64BinopsTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64BinopsTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64BinopsTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64BinopsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_BINOPS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64BinopsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64BinopsTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64BinopsTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64BinopsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64BinopsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64CompareTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64CompareTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_compare(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_COMPARE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_compare_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_COMPARE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64CompareTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Compare".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1026,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1026,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1026,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64CompareTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64CompareTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64CompareTest>::new_run_wasm64_test_run_wasm_liftoff_i64_compare_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64CompareTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64CompareTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_compare(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_COMPARE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_compare_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_COMPARE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64CompareTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Compare".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1026,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1026,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1026,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64CompareTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64CompareTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64CompareTest>::new_run_wasm64_test_run_wasm_turbofan_i64_compare_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_compare(execution_tier: TestExecutionTier) {
    test_i64_cmp(execution_tier, EXPR_I64_EQ, 0, -5109939632699579152, 0x04D700B2536019A3);
    test_i64_cmp(execution_tier, EXPR_I64_NE, 1, -4396926475165209380, 0x52A3328F780C97A3);
    test_i64_cmp(execution_tier, EXPR_I64_LT_S, 0, 0x673636E6306B0578, 0x028EC9ECA78F7227);
    test_i64_cmp(execution_tier, EXPR_I64_LE_S, 1, -5885619698505703174, 0x7C1D21DA3DFD0CCF);
    test_i64_cmp(execution_tier, EXPR_I64_LT_U, 0, 0x7D52166381EC1CE0, 0x59F4A6A9E78CD3D8);
    test_i64_cmp(execution_tier, EXPR_I64_LE_U, 1, -2011250616713699104, -298384174782224964);
    test_i64_cmp(execution_tier, EXPR_I64_GT_S, 0, -7131169017243095423, -3105854438484871647);
    test_i64_cmp(execution_tier, EXPR_I64_GE_S, 1, 0x78DA3B2F73264E0F, 0x6FE5E2A67C501CBE);
    test_i64_cmp(execution_tier, EXPR_I64_GT_U, 0, -8112932891755840087, -3032440141855288942);
    test_i64_cmp(execution_tier, EXPR_I64_GE_U, 0, 0x0886A0C58C7AA224, 0x5DDBE5A81FD7EE47);
}

impl RunWasm64TestRunWasmLiftoffI64CompareTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_COMPARE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64CompareTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_COMPARE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64CompareTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64CompareTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64CompareTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64CompareTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64CompareTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64CompareTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64CompareTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_COMPARE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64CompareTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64CompareTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64CompareTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64CompareTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64CompareTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64CompareTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64CompareTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64CompareTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64CompareTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64CompareTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64CompareTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64CompareTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_COMPARE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64CompareTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64CompareTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64CompareTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64CompareTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64CompareTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ClzTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64ClzTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_clz(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_CLZ_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_clz_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_CLZ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64ClzTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Clz".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1049,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1049,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1049,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64ClzTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64ClzTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64ClzTest>::new_run_wasm64_test_run_wasm_liftoff_i64_clz_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ClzTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64ClzTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_clz(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CLZ_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_clz_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CLZ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64ClzTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Clz".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1049,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1049,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1049,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64ClzTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64ClzTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64ClzTest>::new_run_wasm64_test_run_wasm_turbofan_i64_clz_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_clz(execution_tier: TestExecutionTier) {
    let mut values: [RunWasmI64ClzStruct; 65] = [
        RunWasmI64ClzStruct { expected: 0, input: 0x8000100000000000 },
        RunWasmI64ClzStruct { expected: 1, input: 0x4000050000000000 },
        RunWasmI64ClzStruct { expected: 2, input: 0x2000030000000000 },
        RunWasmI64ClzStruct { expected: 3, input: 0x1000000300000000 },
        RunWasmI64ClzStruct { expected: 4, input: 0x0805000000000000 },
        RunWasmI64ClzStruct { expected: 5, input: 0x0400600000000000 },
        RunWasmI64ClzStruct { expected: 6, input: 0x0200000000000000 },
        RunWasmI64ClzStruct { expected: 7, input: 0x010000A000000000 },
        RunWasmI64ClzStruct { expected: 8, input: 0x00800C0000000000 },
        RunWasmI64ClzStruct { expected: 9, input: 0x0040000000000000 },
        RunWasmI64ClzStruct { expected: 10, input: 0x0020000D00000000 },
        RunWasmI64ClzStruct { expected: 11, input: 0x00100F0000000000 },
        RunWasmI64ClzStruct { expected: 12, input: 0x0008000000000000 },
        RunWasmI64ClzStruct { expected: 13, input: 0x0004100000000000 },
        RunWasmI64ClzStruct { expected: 14, input: 0x0002002000000000 },
        RunWasmI64ClzStruct { expected: 15, input: 0x0001030000000000 },
        RunWasmI64ClzStruct { expected: 16, input: 0x0000804000000000 },
        RunWasmI64ClzStruct { expected: 17, input: 0x0000400500000000 },
        RunWasmI64ClzStruct { expected: 18, input: 0x0000205000000000 },
        RunWasmI64ClzStruct { expected: 19, input: 0x0000170000000000 },
        RunWasmI64ClzStruct { expected: 20, input: 0x0000087000000000 },
        RunWasmI64ClzStruct { expected: 21, input: 0x0000040500000000 },
        RunWasmI64ClzStruct { expected: 22, input: 0x0000020300000000 },
        RunWasmI64ClzStruct { expected: 23, input: 0x0000010100000000 },
        RunWasmI64ClzStruct { expected: 24, input: 0x0000008900000000 },
        RunWasmI64ClzStruct { expected: 25, input: 0x0000004100000000 },
        RunWasmI64ClzStruct { expected: 26, input: 0x0000002200000000 },
        RunWasmI64ClzStruct { expected: 27, input: 0x0000001300000000 },
        RunWasmI64ClzStruct { expected: 28, input: 0x0000000800000000 },
        RunWasmI64ClzStruct { expected: 29, input: 0x0000000400000000 },
        RunWasmI64ClzStruct { expected: 30, input: 0x0000000200000000 },
        RunWasmI64ClzStruct { expected: 31, input: 0x0000000100000000 },
        RunWasmI64ClzStruct { expected: 32, input: 0x0000000080001000 },
        RunWasmI64ClzStruct { expected: 33, input: 0x0000000040000500 },
        RunWasmI64ClzStruct { expected: 34, input: 0x0000000020000300 },
        RunWasmI64ClzStruct { expected: 35, input: 0x0000000010000003 },
        RunWasmI64ClzStruct { expected: 36, input: 0x0000000008050000 },
        RunWasmI64ClzStruct { expected: 37, input: 0x0000000004006000 },
        RunWasmI64ClzStruct { expected: 38, input: 0x0000000002000000 },
        RunWasmI64ClzStruct { expected: 39, input: 0x00000000010000A0 },
        RunWasmI64ClzStruct { expected: 40, input: 0x0000000000800C00 },
        RunWasmI64ClzStruct { expected: 41, input: 0x0000000000400000 },
        RunWasmI64ClzStruct { expected: 42, input: 0x000000000020000D },
        RunWasmI64ClzStruct { expected: 43, input: 0x0000000000100F00 },
        RunWasmI64ClzStruct { expected: 44, input: 0x0000000000080000 },
        RunWasmI64ClzStruct { expected: 45, input: 0x0000000000041000 },
        RunWasmI64ClzStruct { expected: 46, input: 0x0000000000020020 },
        RunWasmI64ClzStruct { expected: 47, input: 0x0000000000010300 },
        RunWasmI64ClzStruct { expected: 48, input: 0x0000000000008040 },
        RunWasmI64ClzStruct { expected: 49, input: 0x0000000000004005 },
        RunWasmI64ClzStruct { expected: 50, input: 0x0000000000002050 },
        RunWasmI64ClzStruct { expected: 51, input: 0x0000000000001700 },
        RunWasmI64ClzStruct { expected: 52, input: 0x0000000000000870 },
        RunWasmI64ClzStruct { expected: 53, input: 0x0000000000000405 },
        RunWasmI64ClzStruct { expected: 54, input: 0x0000000000000203 },
        RunWasmI64ClzStruct { expected: 55, input: 0x0000000000000101 },
        RunWasmI64ClzStruct { expected: 56, input: 0x0000000000000089 },
        RunWasmI64ClzStruct { expected: 57, input: 0x0000000000000041 },
        RunWasmI64ClzStruct { expected: 58, input: 0x0000000000000022 },
        RunWasmI64ClzStruct { expected: 59, input: 0x0000000000000013 },
        RunWasmI64ClzStruct { expected: 60, input: 8 },
        RunWasmI64ClzStruct { expected: 61, input: 4 },
        RunWasmI64ClzStruct { expected: 62, input: 2 },
        RunWasmI64ClzStruct { expected: 63, input: 1 },
        RunWasmI64ClzStruct { expected: 64, input: 0 },
    ];
    rt::object!(r = WasmRunner::<isize, usize>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_I64_CLZ as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let mut i: usize = 0;
    while i < arraysize!(values) {
        let _cmp = cmp_eq_impl_isize_isize(
            (*(&raw mut values as *mut RunWasmI64ClzStruct).add(i)).expected,
            CommonWasmRunner::<isize, usize>::call_4(
                r as *mut CommonWasmRunner<isize, usize>,
                (*(&raw mut values as *mut RunWasmI64ClzStruct).add(i)).input,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"values[i].expected == r.Call(values[i].input)");
        i += 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmI64ClzStruct {
    pub expected: isize,
    pub input: usize,
}

impl RunWasm64TestRunWasmLiftoffI64ClzTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_CLZ_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64ClzTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CLZ_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ClzTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ClzTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ClzTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ClzTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ClzTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ClzTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ClzTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_CLZ_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64ClzTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64ClzTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64ClzTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64ClzTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64ClzTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ClzTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ClzTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ClzTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ClzTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ClzTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ClzTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ClzTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CLZ_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64ClzTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64ClzTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64ClzTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64ClzTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64ClzTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64CtzTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64CtzTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_ctz(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_CTZ_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_ctz_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_CTZ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64CtzTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Ctz".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1094,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1094,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1094,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64CtzTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64CtzTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64CtzTest>::new_run_wasm64_test_run_wasm_liftoff_i64_ctz_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64CtzTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64CtzTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_ctz(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CTZ_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_ctz_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CTZ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64CtzTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Ctz".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1094,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1094,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1094,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64CtzTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64CtzTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64CtzTest>::new_run_wasm64_test_run_wasm_turbofan_i64_ctz_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_ctz(execution_tier: TestExecutionTier) {
    let mut values: [RunWasmI64CtzStruct; 65] = [
        RunWasmI64CtzStruct { expected: 64, input: 0 },
        RunWasmI64CtzStruct { expected: 63, input: 0x8000000000000000 },
        RunWasmI64CtzStruct { expected: 62, input: 0x4000000000000000 },
        RunWasmI64CtzStruct { expected: 61, input: 0x2000000000000000 },
        RunWasmI64CtzStruct { expected: 60, input: 0x1000000000000000 },
        RunWasmI64CtzStruct { expected: 59, input: 0xA800000000000000 },
        RunWasmI64CtzStruct { expected: 58, input: 0xF400000000000000 },
        RunWasmI64CtzStruct { expected: 57, input: 0x6200000000000000 },
        RunWasmI64CtzStruct { expected: 56, input: 0x9100000000000000 },
        RunWasmI64CtzStruct { expected: 55, input: 0xCD80000000000000 },
        RunWasmI64CtzStruct { expected: 54, input: 0x0940000000000000 },
        RunWasmI64CtzStruct { expected: 53, input: 0xAF20000000000000 },
        RunWasmI64CtzStruct { expected: 52, input: 0xAC10000000000000 },
        RunWasmI64CtzStruct { expected: 51, input: 0xE0B8000000000000 },
        RunWasmI64CtzStruct { expected: 50, input: 0x9CE4000000000000 },
        RunWasmI64CtzStruct { expected: 49, input: 0xC792000000000000 },
        RunWasmI64CtzStruct { expected: 48, input: 0xB8F1000000000000 },
        RunWasmI64CtzStruct { expected: 47, input: 0x3B9F800000000000 },
        RunWasmI64CtzStruct { expected: 46, input: 0xDB4C400000000000 },
        RunWasmI64CtzStruct { expected: 45, input: 0xE9A3200000000000 },
        RunWasmI64CtzStruct { expected: 44, input: 0xFCA6100000000000 },
        RunWasmI64CtzStruct { expected: 43, input: 0x6C8A780000000000 },
        RunWasmI64CtzStruct { expected: 42, input: 0x8CE5A40000000000 },
        RunWasmI64CtzStruct { expected: 41, input: 0xCB7D020000000000 },
        RunWasmI64CtzStruct { expected: 40, input: 0xCB4DC10000000000 },
        RunWasmI64CtzStruct { expected: 39, input: 0xDFBEC58000000000 },
        RunWasmI64CtzStruct { expected: 38, input: 0x27A9DB4000000000 },
        RunWasmI64CtzStruct { expected: 37, input: 0xDE3BCB2000000000 },
        RunWasmI64CtzStruct { expected: 36, input: 0xD7E8A61000000000 },
        RunWasmI64CtzStruct { expected: 35, input: 0x9AFDBC8800000000 },
        RunWasmI64CtzStruct { expected: 34, input: 0x9AFDBC8400000000 },
        RunWasmI64CtzStruct { expected: 33, input: 0x9AFDBC8200000000 },
        RunWasmI64CtzStruct { expected: 32, input: 0x9AFDBC8100000000 },
        RunWasmI64CtzStruct { expected: 31, input: 0x0000000080000000 },
        RunWasmI64CtzStruct { expected: 30, input: 0x0000000040000000 },
        RunWasmI64CtzStruct { expected: 29, input: 0x0000000020000000 },
        RunWasmI64CtzStruct { expected: 28, input: 0x0000000010000000 },
        RunWasmI64CtzStruct { expected: 27, input: 0x00000000A8000000 },
        RunWasmI64CtzStruct { expected: 26, input: 0x00000000F4000000 },
        RunWasmI64CtzStruct { expected: 25, input: 0x0000000062000000 },
        RunWasmI64CtzStruct { expected: 24, input: 0x0000000091000000 },
        RunWasmI64CtzStruct { expected: 23, input: 0x00000000CD800000 },
        RunWasmI64CtzStruct { expected: 22, input: 0x0000000009400000 },
        RunWasmI64CtzStruct { expected: 21, input: 0x00000000AF200000 },
        RunWasmI64CtzStruct { expected: 20, input: 0x00000000AC100000 },
        RunWasmI64CtzStruct { expected: 19, input: 0x00000000E0B80000 },
        RunWasmI64CtzStruct { expected: 18, input: 0x000000009CE40000 },
        RunWasmI64CtzStruct { expected: 17, input: 0x00000000C7920000 },
        RunWasmI64CtzStruct { expected: 16, input: 0x00000000B8F10000 },
        RunWasmI64CtzStruct { expected: 15, input: 0x000000003B9F8000 },
        RunWasmI64CtzStruct { expected: 14, input: 0x00000000DB4C4000 },
        RunWasmI64CtzStruct { expected: 13, input: 0x00000000E9A32000 },
        RunWasmI64CtzStruct { expected: 12, input: 0x00000000FCA61000 },
        RunWasmI64CtzStruct { expected: 11, input: 0x000000006C8A7800 },
        RunWasmI64CtzStruct { expected: 10, input: 0x000000008CE5A400 },
        RunWasmI64CtzStruct { expected: 9, input: 0x00000000CB7D0200 },
        RunWasmI64CtzStruct { expected: 8, input: 0x00000000CB4DC100 },
        RunWasmI64CtzStruct { expected: 7, input: 0x00000000DFBEC580 },
        RunWasmI64CtzStruct { expected: 6, input: 0x0000000027A9DB40 },
        RunWasmI64CtzStruct { expected: 5, input: 0x00000000DE3BCB20 },
        RunWasmI64CtzStruct { expected: 4, input: 0x00000000D7E8A610 },
        RunWasmI64CtzStruct { expected: 3, input: 0x000000009AFDBC88 },
        RunWasmI64CtzStruct { expected: 2, input: 0x000000009AFDBC84 },
        RunWasmI64CtzStruct { expected: 1, input: 0x000000009AFDBC82 },
        RunWasmI64CtzStruct { expected: 0, input: 0x000000009AFDBC81 },
    ];
    rt::object!(r = WasmRunner::<isize, usize>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_I64_CTZ as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let mut i: usize = 0;
    while i < arraysize!(values) {
        let _cmp = cmp_eq_impl_isize_isize(
            (*(&raw mut values as *mut RunWasmI64CtzStruct).add(i)).expected,
            CommonWasmRunner::<isize, usize>::call_4(
                r as *mut CommonWasmRunner<isize, usize>,
                (*(&raw mut values as *mut RunWasmI64CtzStruct).add(i)).input,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"values[i].expected == r.Call(values[i].input)");
        i += 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmI64CtzStruct {
    pub expected: isize,
    pub input: usize,
}

impl RunWasm64TestRunWasmLiftoffI64CtzTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_CTZ_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64CtzTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CTZ_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64CtzTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64CtzTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64CtzTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64CtzTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64CtzTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64CtzTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64CtzTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_CTZ_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64CtzTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64CtzTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64CtzTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64CtzTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64CtzTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64CtzTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64CtzTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64CtzTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64CtzTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64CtzTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64CtzTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64CtzTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_CTZ_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64CtzTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64CtzTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64CtzTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64CtzTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64CtzTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64Popcnt2Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64Popcnt2Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_popcnt2(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_POPCNT2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_popcnt2_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_POPCNT2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64Popcnt2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Popcnt2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1139,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1139,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1139,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64Popcnt2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64Popcnt2Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64Popcnt2Test>::new_run_wasm64_test_run_wasm_liftoff_i64_popcnt2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64Popcnt2Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64Popcnt2Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_popcnt2(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_POPCNT2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_popcnt2_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_POPCNT2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64Popcnt2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Popcnt2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1139,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1139,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1139,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64Popcnt2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64Popcnt2Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64Popcnt2Test>::new_run_wasm64_test_run_wasm_turbofan_i64_popcnt2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_popcnt2(execution_tier: TestExecutionTier) {
    let mut values: [RunWasmI64Popcnt2Struct; 5] = [
        RunWasmI64Popcnt2Struct { expected: 64, input: 0xFFFFFFFFFFFFFFFF },
        RunWasmI64Popcnt2Struct { expected: 0, input: 0 },
        RunWasmI64Popcnt2Struct { expected: 2, input: 0x0000080000008000 },
        RunWasmI64Popcnt2Struct { expected: 26, input: 0x1123456782345678 },
        RunWasmI64Popcnt2Struct { expected: 38, input: 0xFFEDCBA09EDCBA09 },
    ];
    rt::object!(r = WasmRunner::<isize, usize>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_I64_POPCNT as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let mut i: usize = 0;
    while i < arraysize!(values) {
        let _cmp = cmp_eq_impl_isize_isize(
            (*(&raw mut values as *mut RunWasmI64Popcnt2Struct).add(i)).expected,
            CommonWasmRunner::<isize, usize>::call_4(
                r as *mut CommonWasmRunner<isize, usize>,
                (*(&raw mut values as *mut RunWasmI64Popcnt2Struct).add(i)).input,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"values[i].expected == r.Call(values[i].input)");
        i += 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmI64Popcnt2Struct {
    pub expected: isize,
    pub input: usize,
}

impl RunWasm64TestRunWasmLiftoffI64Popcnt2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_POPCNT2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64Popcnt2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_POPCNT2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64Popcnt2TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64Popcnt2Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64Popcnt2Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64Popcnt2Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64Popcnt2Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64Popcnt2Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64Popcnt2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_POPCNT2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64Popcnt2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64Popcnt2TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64Popcnt2Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64Popcnt2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64Popcnt2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64Popcnt2TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64Popcnt2Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64Popcnt2Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64Popcnt2Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64Popcnt2Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64Popcnt2Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64Popcnt2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_POPCNT2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64Popcnt2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64Popcnt2TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64Popcnt2Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64Popcnt2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64Popcnt2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test the WasmRunner with an Int64 return value and different numbers of
/// Int64 parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64WasmRunnerTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64WasmRunnerTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test the WasmRunner with an Int64 return value and different numbers of
        // Int64 parameters.
        run_wasm_i64_wasm_runner(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_WASM_RUNNER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_wasm_runner_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_WASM_RUNNER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64WasmRunnerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64WasmRunner".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1158,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64WasmRunnerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64WasmRunnerTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64WasmRunnerTest>::new_run_wasm64_test_run_wasm_liftoff_i64_wasm_runner_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64WasmRunnerTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64WasmRunnerTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test the WasmRunner with an Int64 return value and different numbers of
        // Int64 parameters.
        run_wasm_i64_wasm_runner(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_WASM_RUNNER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_wasm_runner_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_WASM_RUNNER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64WasmRunnerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64WasmRunner".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1158,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1158,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1158,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64WasmRunnerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64WasmRunnerTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64WasmRunnerTest>::new_run_wasm64_test_run_wasm_turbofan_i64_wasm_runner_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_wasm_runner(execution_tier: TestExecutionTier) {
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        rt::object!(r = WasmRunner_2::<isize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I64_CONST as u8,
                    ((i & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 7) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 14) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 21) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 28) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 35) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 42) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 49) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    (((i >> 56) & ((1i32 << 7) - 1) as isize) | 0x80) as u8,
                    ((i >> 63) & ((1i32 << 7) - 1) as isize) as u8,
                ] as *const [u8; 11] as *const u8,
                __size: 11,
            },
        );
        let _cmp = cmp_eq_impl_isize_isize(i, CommonWasmRunner_3::<isize>::call(r as *mut CommonWasmRunner_3<isize>));
        rt::check!(_cmp, v8_fatal, c"i == r.Call()");
    }
    {
        rt::object!(r = WasmRunner::<isize, isize>::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> { __begin: &[EXPR_LOCAL_GET as u8, 0] as *const [u8; 2] as *const u8, __size: 2 },
        );
        let range_2 = ValueHelper::int64_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = cmp_eq_impl_isize_isize(
                i,
                CommonWasmRunner::<isize, isize>::call_4(r as *mut CommonWasmRunner<isize, isize>, i),
            );
            rt::check!(_cmp, v8_fatal, c"i == r.Call(i)");
        }
    }
    {
        rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_XOR as u8] as *const [u8; 5]
                    as *const u8,
                __size: 5,
            },
        );
        let range_2 = ValueHelper::int64_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            let range_3 = ValueHelper::int64_vector();
            for j in rt::values(range_3.begin(), range_3.end()) {
                let _cmp = cmp_eq_impl_isize_isize(
                    i ^ j,
                    CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i, j),
                );
                rt::check!(_cmp, v8_fatal, c"i ^ j == r.Call(i, j)");
            }
        }
    }
    {
        rt::object!(r = WasmRunnerIsizeIsizeIsize_2::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_LOCAL_GET as u8,
                    1,
                    EXPR_LOCAL_GET as u8,
                    2,
                    EXPR_I64_XOR as u8,
                    EXPR_I64_XOR as u8,
                ] as *const [u8; 8] as *const u8,
                __size: 8,
            },
        );
        let range_2 = ValueHelper::int64_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            let range_3 = ValueHelper::int64_vector();
            for j in rt::values(range_3.begin(), range_3.end()) {
                let _cmp = cmp_eq_impl_isize_isize(
                    i ^ j ^ j,
                    CommonWasmRunnerIsizeIsizeIsize_2::call_2(r as *mut CommonWasmRunnerIsizeIsizeIsize_2, i, j, j),
                );
                rt::check!(_cmp, v8_fatal, c"i ^ j ^ j == r.Call(i, j, j)");
                let _cmp = cmp_eq_impl_isize_isize(
                    j ^ i ^ j,
                    CommonWasmRunnerIsizeIsizeIsize_2::call_2(r as *mut CommonWasmRunnerIsizeIsizeIsize_2, j, i, j),
                );
                rt::check!(_cmp, v8_fatal, c"j ^ i ^ j == r.Call(j, i, j)");
                let _cmp = cmp_eq_impl_isize_isize(
                    j ^ j ^ i,
                    CommonWasmRunnerIsizeIsizeIsize_2::call_2(r as *mut CommonWasmRunnerIsizeIsizeIsize_2, j, j, i),
                );
                rt::check!(_cmp, v8_fatal, c"j ^ j ^ i == r.Call(j, j, i)");
            }
        }
    }
    {
        rt::object!(r = WasmRunnerIsizeIsizeIsize::construct(execution_tier));
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_LOCAL_GET as u8,
                    1,
                    EXPR_LOCAL_GET as u8,
                    2,
                    EXPR_LOCAL_GET as u8,
                    3,
                    EXPR_I64_XOR as u8,
                    EXPR_I64_XOR as u8,
                    EXPR_I64_XOR as u8,
                ] as *const [u8; 11] as *const u8,
                __size: 11,
            },
        );
        let range_2 = ValueHelper::int64_vector();
        for i in rt::values(range_2.begin(), range_2.end()) {
            let range_3 = ValueHelper::int64_vector();
            for j in rt::values(range_3.begin(), range_3.end()) {
                let _cmp = cmp_eq_impl_isize_isize(
                    i ^ j ^ j ^ j,
                    CommonWasmRunnerIsizeIsizeIsize::call(r as *mut CommonWasmRunnerIsizeIsizeIsize, i, j, j, j),
                );
                rt::check!(_cmp, v8_fatal, c"i ^ j ^ j ^ j == r.Call(i, j, j, j)");
                let _cmp = cmp_eq_impl_isize_isize(
                    j ^ i ^ j ^ j,
                    CommonWasmRunnerIsizeIsizeIsize::call(r as *mut CommonWasmRunnerIsizeIsizeIsize, j, i, j, j),
                );
                rt::check!(_cmp, v8_fatal, c"j ^ i ^ j ^ j == r.Call(j, i, j, j)");
                let _cmp = cmp_eq_impl_isize_isize(
                    j ^ j ^ i ^ j,
                    CommonWasmRunnerIsizeIsizeIsize::call(r as *mut CommonWasmRunnerIsizeIsizeIsize, j, j, i, j),
                );
                rt::check!(_cmp, v8_fatal, c"j ^ j ^ i ^ j == r.Call(j, j, i, j)");
                let _cmp = cmp_eq_impl_isize_isize(
                    j ^ j ^ j ^ i,
                    CommonWasmRunnerIsizeIsizeIsize::call(r as *mut CommonWasmRunnerIsizeIsizeIsize, j, j, j, i),
                );
                rt::check!(_cmp, v8_fatal, c"j ^ j ^ j ^ i == r.Call(j, j, j, i)");
            }
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64WasmRunnerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_WASM_RUNNER_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test the WasmRunner with an Int64 return value and different numbers of
        // Int64 parameters.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64WasmRunnerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_WASM_RUNNER_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test the WasmRunner with an Int64 return value and different numbers of
        // Int64 parameters.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64WasmRunnerTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64WasmRunnerTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64WasmRunnerTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64WasmRunnerTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64WasmRunnerTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64WasmRunnerTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64WasmRunnerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_WASM_RUNNER_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64WasmRunnerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64WasmRunnerTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64WasmRunnerTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64WasmRunnerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64WasmRunnerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64WasmRunnerTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64WasmRunnerTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64WasmRunnerTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64WasmRunnerTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64WasmRunnerTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64WasmRunnerTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64WasmRunnerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_WASM_RUNNER_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64WasmRunnerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64WasmRunnerTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64WasmRunnerTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64WasmRunnerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64WasmRunnerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffCallInt64SubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffCallInt64SubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_call_int64_sub(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_CALL_INT64_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_call_int64_sub_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_CALL_INT64_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffCallInt64SubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Call_Int64Sub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1205,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1205,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1205,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffCallInt64SubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffCallInt64SubTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffCallInt64SubTest>::new_run_wasm64_test_run_wasm_liftoff_call_int64_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanCallInt64SubTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanCallInt64SubTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_call_int64_sub(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_CALL_INT64_SUB_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_call_int64_sub_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_CALL_INT64_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanCallInt64SubTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Call_Int64Sub".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1205,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1205,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1205,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanCallInt64SubTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanCallInt64SubTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanCallInt64SubTest>::new_run_wasm64_test_run_wasm_turbofan_call_int64_sub_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_call_int64_sub(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
    // Build the target function.
    let sigs = rt::room!(TestSignatures);
    let t = WasmRunnerBase::new_function_function_sig(
        r as *mut WasmRunnerBase,
        TestSignatures::l_ll(),
        std::ptr::null::<i8>(),
    );
    WasmFunctionCompiler::build(
        t,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_SUB as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    // Build the caller function.
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                1,
                EXPR_CALL_FUNCTION as u8,
                WasmFunctionCompiler::function_index(t) as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::int64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let _cmp = cmp_eq_impl_isize_isize(
                sub_with_wraparound_isize(i, j),
                CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i, j),
            );
            rt::check!(_cmp, v8_fatal, c"base::SubWithWraparound(i, j) == r.Call(i, j)");
        }
    }
}

impl RunWasm64TestRunWasmLiftoffCallInt64SubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_CALL_INT64_SUB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanCallInt64SubTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_CALL_INT64_SUB_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffCallInt64SubTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallInt64SubTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallInt64SubTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallInt64SubTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallInt64SubTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallInt64SubTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCallInt64SubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_CALL_INT64_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffCallInt64SubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffCallInt64SubTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffCallInt64SubTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffCallInt64SubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffCallInt64SubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanCallInt64SubTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallInt64SubTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallInt64SubTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallInt64SubTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallInt64SubTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallInt64SubTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCallInt64SubTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_CALL_INT64_SUB_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanCallInt64SubTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanCallInt64SubTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanCallInt64SubTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanCallInt64SubTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanCallInt64SubTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffLoadStoreI64SxTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffLoadStoreI64SxTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_load_store_i64_sx(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_LOAD_STORE_I64_SX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_load_store_i64_sx_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_LOAD_STORE_I64_SX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffLoadStoreI64SxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_LoadStoreI64_sx".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1223,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1223,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1223,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffLoadStoreI64SxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffLoadStoreI64SxTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffLoadStoreI64SxTest>::new_run_wasm64_test_run_wasm_liftoff_load_store_i64_sx_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanLoadStoreI64SxTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanLoadStoreI64SxTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_load_store_i64_sx(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_LOAD_STORE_I64_SX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_load_store_i64_sx_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_LOAD_STORE_I64_SX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanLoadStoreI64SxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_LoadStoreI64_sx".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1223,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1223,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1223,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanLoadStoreI64SxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanLoadStoreI64SxTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanLoadStoreI64SxTest>::new_run_wasm64_test_run_wasm_turbofan_load_store_i64_sx_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_load_store_i64_sx(execution_tier: TestExecutionTier) {
    let mut loads: [u8; 4] =
        [EXPR_I64_LOAD_MEM8_S as u8, EXPR_I64_LOAD_MEM16_S as u8, EXPR_I64_LOAD_MEM32_S as u8, EXPR_I64_LOAD_MEM as u8];
    let mut m: usize = 0;
    while m < arraysize!(loads) {
        {
            rt::object!(r = WasmRunner_2::<isize>::construct(execution_tier));
            let memory = TestingModuleBuilder::add_memory_elems_u8(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                WASM_PAGE_SIZE as u32,
                AddressType::I32,
            );
            let mut code: [u8; 15] = [
                EXPR_I32_CONST as u8,
                /* -- */ 8,
                EXPR_I32_CONST as u8,
                /* -- */ 0,
                /* -- */ *(&raw mut loads as *mut u8).add(m),
                /* -- */ 0,
                /* -- */ 0,
                /* -- */ EXPR_I64_STORE_MEM as u8,
                /* -- */ 0,
                /* -- */ 0,
                EXPR_I32_CONST as u8,
                /* -- */ 0,
                /* -- */ *(&raw mut loads as *mut u8).add(m),
                /* -- */ 0,
                /* -- */ 0,
            ];
            WasmRunnerBase::build_str(
                r as *mut WasmRunnerBase,
                &raw mut code as *const u8,
                (&raw mut code as *mut u8).add(arraysize!(code)),
            );
            // Try a bunch of different negative values.
            let mut i: i32 = -1;
            while i >= -128 {
                let size: i32 = 1 << m;
                TestingModuleBuilder::blank_memory(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
                *memory.offset((size - 1) as isize) = i as u8; // set the high order byte.
                let expected = ((i as usize) << ((size - 1) * 8)) as isize;
                let _cmp = cmp_eq_impl_isize_isize(
                    expected,
                    CommonWasmRunner_3::<isize>::call(r as *mut CommonWasmRunner_3<isize>),
                );
                rt::check!(_cmp, v8_fatal, c"expected == r.Call()");
                let _cmp = cmp_eq_impl_2(i as u8, *memory.offset((8 + size - 1) as isize));
                rt::check!(_cmp, v8_fatal, c"static_cast<uint8_t>(i) == memory[8 + size - 1]");
                for j in size..8 {
                    let _cmp = cmp_eq_impl_i32_2(255, *memory.offset((8 + j) as isize));
                    rt::check!(_cmp, v8_fatal, c"255 == memory[8 + j]");
                }
                i -= 11;
            }
        }
        m += 1;
    }
}

impl RunWasm64TestRunWasmLiftoffLoadStoreI64SxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_LOAD_STORE_I64_SX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanLoadStoreI64SxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_LOAD_STORE_I64_SX_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffLoadStoreI64SxTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadStoreI64SxTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadStoreI64SxTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadStoreI64SxTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadStoreI64SxTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadStoreI64SxTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadStoreI64SxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_LOAD_STORE_I64_SX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffLoadStoreI64SxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffLoadStoreI64SxTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffLoadStoreI64SxTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffLoadStoreI64SxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffLoadStoreI64SxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanLoadStoreI64SxTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadStoreI64SxTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadStoreI64SxTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadStoreI64SxTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadStoreI64SxTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadStoreI64SxTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadStoreI64SxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_LOAD_STORE_I64_SX_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanLoadStoreI64SxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanLoadStoreI64SxTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanLoadStoreI64SxTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanLoadStoreI64SxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanLoadStoreI64SxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ReinterpretF64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64ReinterpretF64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_reinterpret_f64(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REINTERPRET_F64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_reinterpret_f64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REINTERPRET_F64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64ReinterpretF64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64ReinterpretF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1266,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1266,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1266,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64ReinterpretF64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64ReinterpretF64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64ReinterpretF64Test>::new_run_wasm64_test_run_wasm_liftoff_i64_reinterpret_f64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ReinterpretF64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64ReinterpretF64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_reinterpret_f64(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REINTERPRET_F64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_reinterpret_f64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REINTERPRET_F64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64ReinterpretF64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64ReinterpretF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1266,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1266,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1266,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64ReinterpretF64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64ReinterpretF64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64ReinterpretF64Test>::new_run_wasm64_test_run_wasm_turbofan_i64_reinterpret_f64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_reinterpret_f64(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<isize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<isize>()) as u32,
        AddressType::I32,
    );
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                load_store_opcode_of(MachineType::Float64(), false) as u8,
                0,
                0,
                EXPR_I64_REINTERPRET_F64 as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    let range = ValueHelper::int32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = mul_with_wraparound_isize(i as isize, 0x300010001);
        TestingModuleBuilder::write_memory::<isize>(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            memory.add(0),
            expected,
        );
        let _cmp =
            cmp_eq_impl_isize_isize(expected, CommonWasmRunner_3::<isize>::call(r as *mut CommonWasmRunner_3<isize>));
        rt::check!(_cmp, v8_fatal, c"expected == r.Call()");
    }
}

impl RunWasm64TestRunWasmLiftoffI64ReinterpretF64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REINTERPRET_F64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64ReinterpretF64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REINTERPRET_F64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64ReinterpretF64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ReinterpretF64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ReinterpretF64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ReinterpretF64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ReinterpretF64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ReinterpretF64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64ReinterpretF64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_REINTERPRET_F64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64ReinterpretF64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64ReinterpretF64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64ReinterpretF64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64ReinterpretF64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64ReinterpretF64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64ReinterpretF64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ReinterpretF64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ReinterpretF64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ReinterpretF64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ReinterpretF64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ReinterpretF64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64ReinterpretF64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_REINTERPRET_F64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64ReinterpretF64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64ReinterpretF64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64ReinterpretF64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64ReinterpretF64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64ReinterpretF64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_signalling_nan_survives_i64_reinterpret_f64(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_SIGNALLING_NAN_SURVIVES_I64_REINTERPRET_F64_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_signalling_nan_survives_i64_reinterpret_f64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_SIGNALLING_NAN_SURVIVES_I64_REINTERPRET_F64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_SignallingNanSurvivesI64ReinterpretF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1282,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1282,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1282,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test>::new_run_wasm64_test_run_wasm_liftoff_signalling_nan_survives_i64_reinterpret_f64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_signalling_nan_survives_i64_reinterpret_f64(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_SIGNALLING_NAN_SURVIVES_I64_REINTERPRET_F64_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_signalling_nan_survives_i64_reinterpret_f64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_SIGNALLING_NAN_SURVIVES_I64_REINTERPRET_F64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_SignallingNanSurvivesI64ReinterpretF64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1282,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1282,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1282,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test>::new_run_wasm64_test_run_wasm_turbofan_signalling_nan_survives_i64_reinterpret_f64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_signalling_nan_survives_i64_reinterpret_f64(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<isize>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_F64_CONST as u8, 0, 0, 0, 0, 0, 0, 0xF4, 0x7F, EXPR_I64_REINTERPRET_F64 as u8]
                as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    // This is a signalling nan.
    let _cmp = cmp_eq_impl_isize_isize(
        0x7FF4000000000000,
        CommonWasmRunner_3::<isize>::call(r as *mut CommonWasmRunner_3<isize>),
    );
    rt::check!(_cmp, v8_fatal, c"0x7FF4000000000000 == r.Call()");
}

impl RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_SIGNALLING_NAN_SURVIVES_I64_REINTERPRET_F64_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_SIGNALLING_NAN_SURVIVES_I64_REINTERPRET_F64_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test),
    pub setup: unsafe fn(
        *mut RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_SIGNALLING_NAN_SURVIVES_I64_REINTERPRET_F64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffSignallingNanSurvivesI64ReinterpretF64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test),
    pub setup: unsafe fn(
        *mut RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_SIGNALLING_NAN_SURVIVES_I64_REINTERPRET_F64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanSignallingNanSurvivesI64ReinterpretF64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffF64ReinterpretI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffF64ReinterpretI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f64_reinterpret_i64(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F64_REINTERPRET_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_f64_reinterpret_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F64_REINTERPRET_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffF64ReinterpretI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_F64ReinterpretI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1291,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1291,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1291,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffF64ReinterpretI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffF64ReinterpretI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffF64ReinterpretI64Test>::new_run_wasm64_test_run_wasm_liftoff_f64_reinterpret_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanF64ReinterpretI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanF64ReinterpretI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_f64_reinterpret_i64(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F64_REINTERPRET_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_f64_reinterpret_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F64_REINTERPRET_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanF64ReinterpretI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_F64ReinterpretI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1291,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1291,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1291,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanF64ReinterpretI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanF64ReinterpretI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanF64ReinterpretI64Test>::new_run_wasm64_test_run_wasm_turbofan_f64_reinterpret_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_f64_reinterpret_i64(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<isize, isize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<isize>()) as u32,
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
                EXPR_F64_REINTERPRET_I64 as u8,
                load_store_opcode_of(MachineType::Float64(), true) as u8,
                0,
                0,
                EXPR_LOCAL_GET as u8,
                0,
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    let range = ValueHelper::int32_vector();
    for i in rt::values(range.begin(), range.end()) {
        let expected = mul_with_wraparound_isize(i as isize, 0x300010001);
        let _cmp = cmp_eq_impl_isize_isize(
            expected,
            CommonWasmRunner::<isize, isize>::call_4(r as *mut CommonWasmRunner<isize, isize>, expected),
        );
        rt::check!(_cmp, v8_fatal, c"expected == r.Call(expected)");
        let _cmp = cmp_eq_impl_isize_isize(
            expected,
            TestingModuleBuilder::read_memory::<isize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"expected == r.builder().ReadMemory<int64_t>(&memory[0])");
    }
}

impl RunWasm64TestRunWasmLiftoffF64ReinterpretI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F64_REINTERPRET_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanF64ReinterpretI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F64_REINTERPRET_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffF64ReinterpretI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64ReinterpretI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64ReinterpretI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64ReinterpretI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64ReinterpretI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64ReinterpretI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffF64ReinterpretI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_F64_REINTERPRET_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffF64ReinterpretI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffF64ReinterpretI64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffF64ReinterpretI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffF64ReinterpretI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffF64ReinterpretI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanF64ReinterpretI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64ReinterpretI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64ReinterpretI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64ReinterpretI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64ReinterpretI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64ReinterpretI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanF64ReinterpretI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_F64_REINTERPRET_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanF64ReinterpretI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanF64ReinterpretI64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanF64ReinterpretI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanF64ReinterpretI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanF64ReinterpretI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffLoadMemI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffLoadMemI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_load_mem_i64(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_LOAD_MEM_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_load_mem_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_LOAD_MEM_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffLoadMemI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_LoadMemI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1308,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1308,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1308,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffLoadMemI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffLoadMemI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffLoadMemI64Test>::new_run_wasm64_test_run_wasm_liftoff_load_mem_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanLoadMemI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanLoadMemI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_load_mem_i64(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_LOAD_MEM_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_load_mem_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_LOAD_MEM_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanLoadMemI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_LoadMemI64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1308,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1308,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1308,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanLoadMemI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanLoadMemI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanLoadMemI64Test>::new_run_wasm64_test_run_wasm_turbofan_load_mem_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_load_mem_i64(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<isize>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<isize>()) as u32,
        AddressType::I32,
    );
    TestingModuleBuilder::randomize_memory(WasmRunnerBase::builder(r as *mut WasmRunnerBase), 1111);
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                load_store_opcode_of(MachineType::Int64(), false) as u8,
                0,
                0,
            ] as *const [u8; 5] as *const u8,
            __size: 5,
        },
    );
    TestingModuleBuilder::write_memory::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        0x1ABBCCDD00112233,
    );
    let _cmp = cmp_eq_impl_isize_i64(
        0x1ABBCCDD00112233,
        CommonWasmRunner_3::<isize>::call(r as *mut CommonWasmRunner_3<isize>),
    );
    rt::check!(_cmp, v8_fatal, c"0x1ABBCCDD00112233LL == r.Call()");
    TestingModuleBuilder::write_memory::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        0x33AABBCCDD001122,
    );
    let _cmp = cmp_eq_impl_isize_i64(
        0x33AABBCCDD001122,
        CommonWasmRunner_3::<isize>::call(r as *mut CommonWasmRunner_3<isize>),
    );
    rt::check!(_cmp, v8_fatal, c"0x33AABBCCDD001122LL == r.Call()");
    TestingModuleBuilder::write_memory::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        memory.add(0),
        77777777,
    );
    let _cmp = cmp_eq_impl_isize_i32(77777777, CommonWasmRunner_3::<isize>::call(r as *mut CommonWasmRunner_3<isize>));
    rt::check!(_cmp, v8_fatal, c"77777777 == r.Call()");
}

impl RunWasm64TestRunWasmLiftoffLoadMemI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_LOAD_MEM_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanLoadMemI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_LOAD_MEM_I64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffLoadMemI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadMemI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadMemI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadMemI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadMemI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadMemI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadMemI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_LOAD_MEM_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffLoadMemI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffLoadMemI64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffLoadMemI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffLoadMemI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffLoadMemI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanLoadMemI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadMemI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadMemI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadMemI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadMemI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadMemI64Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadMemI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_LOAD_MEM_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanLoadMemI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanLoadMemI64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanLoadMemI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanLoadMemI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanLoadMemI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_load_mem_i64_alignment(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_LOAD_MEM_I64_ALIGNMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_load_mem_i64_alignment_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_LOAD_MEM_I64_ALIGNMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_LoadMemI64_alignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1326,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1326,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1326,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest>::new_run_wasm64_test_run_wasm_liftoff_load_mem_i64_alignment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_load_mem_i64_alignment(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_LOAD_MEM_I64_ALIGNMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_load_mem_i64_alignment_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_LOAD_MEM_I64_ALIGNMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_LoadMemI64_alignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1326,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1326,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1326,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest>::new_run_wasm64_test_run_wasm_turbofan_load_mem_i64_alignment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_load_mem_i64_alignment(execution_tier: TestExecutionTier) {
    let mut alignment: u8 = 0;
    while alignment <= 3 {
        {
            rt::object!(r = WasmRunner_2::<isize>::construct(execution_tier));
            let memory = TestingModuleBuilder::add_memory_elems::<isize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                (WASM_PAGE_SIZE / size_of::<isize>()) as u32,
                AddressType::I32,
            );
            TestingModuleBuilder::randomize_memory(WasmRunnerBase::builder(r as *mut WasmRunnerBase), 1111);
            WasmRunnerBase::build(
                r as *mut WasmRunnerBase,
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_I32_CONST as u8,
                        0 & (1u8 << 7).wrapping_sub(1),
                        load_store_opcode_of(MachineType::Int64(), false) as u8,
                        alignment,
                        0,
                    ] as *const [u8; 5] as *const u8,
                    __size: 5,
                },
            );
            TestingModuleBuilder::write_memory::<isize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                0x1ABBCCDD00112233,
            );
            let _cmp = cmp_eq_impl_isize_i64(
                0x1ABBCCDD00112233,
                CommonWasmRunner_3::<isize>::call(r as *mut CommonWasmRunner_3<isize>),
            );
            rt::check!(_cmp, v8_fatal, c"0x1ABBCCDD00112233LL == r.Call()");
            TestingModuleBuilder::write_memory::<isize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                0x33AABBCCDD001122,
            );
            let _cmp = cmp_eq_impl_isize_i64(
                0x33AABBCCDD001122,
                CommonWasmRunner_3::<isize>::call(r as *mut CommonWasmRunner_3<isize>),
            );
            rt::check!(_cmp, v8_fatal, c"0x33AABBCCDD001122LL == r.Call()");
            TestingModuleBuilder::write_memory::<isize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                77777777,
            );
            let _cmp =
                cmp_eq_impl_isize_i32(77777777, CommonWasmRunner_3::<isize>::call(r as *mut CommonWasmRunner_3<isize>));
            rt::check!(_cmp, v8_fatal, c"77777777 == r.Call()");
        }
        alignment += 1;
    }
}

impl RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_LOAD_MEM_I64_ALIGNMENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_LOAD_MEM_I64_ALIGNMENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_LOAD_MEM_I64_ALIGNMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffLoadMemI64AlignmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_LOAD_MEM_I64_ALIGNMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanLoadMemI64AlignmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffMemI64SumTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffMemI64SumTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_mem_i64_sum(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MEM_I64_SUM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_mem_i64_sum_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MEM_I64_SUM_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffMemI64SumTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_MemI64_Sum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1347,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1347,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1347,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffMemI64SumTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffMemI64SumTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffMemI64SumTest>::new_run_wasm64_test_run_wasm_liftoff_mem_i64_sum_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanMemI64SumTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanMemI64SumTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_mem_i64_sum(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MEM_I64_SUM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_mem_i64_sum_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MEM_I64_SUM_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanMemI64SumTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_MemI64_Sum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1347,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1347,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1347,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanMemI64SumTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanMemI64SumTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanMemI64SumTest>::new_run_wasm64_test_run_wasm_turbofan_mem_i64_sum_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_mem_i64_sum(execution_tier: TestExecutionTier) {
    let num_elems: i32 = 20;
    rt::object!(r = WasmRunner::<usize, i32>::construct(execution_tier));
    let memory = TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<usize>()) as u32,
        AddressType::I32,
    );
    let sum = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, WASM_I64.to_value_type());
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOOP as u8,
                VOID_CODE,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_IF as u8,
                VOID_CODE,
                EXPR_BLOCK as u8,
                VOID_CODE,
                EXPR_LOCAL_GET as u8,
                sum,
                EXPR_LOCAL_GET as u8,
                0u8,
                load_store_opcode_of(MachineType::Int64(), false) as u8,
                0u8,
                0u8,
                EXPR_I64_ADD as u8,
                EXPR_LOCAL_SET as u8,
                sum,
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_I32_CONST as u8,
                8 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_SUB as u8,
                EXPR_LOCAL_SET as u8,
                0u8,
                EXPR_END as u8,
                EXPR_BR as u8,
                1u8,
                EXPR_END as u8,
                EXPR_END as u8,
                EXPR_LOCAL_GET as u8,
                1u8,
            ] as *const [u8; 32] as *const u8,
            __size: 32,
        },
    );
    // Run 4 trials.
    for i in 0..3i32 {
        TestingModuleBuilder::randomize_memory(WasmRunnerBase::builder(r as *mut WasmRunnerBase), (i * 33) as u32);
        let mut expected: usize = 0;
        let mut j = (num_elems - 1) as usize;
        while j > 0 {
            expected = expected.wrapping_add(TestingModuleBuilder::read_memory::<usize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(j),
            ));
            j -= 1;
        }
        let result =
            CommonWasmRunner::<usize, i32>::call_6(r as *mut CommonWasmRunner<usize, i32>, 8 * (num_elems - 1));
        check_eq_3!(expected, result, c"expected == result");
    }
}

impl RunWasm64TestRunWasmLiftoffMemI64SumTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MEM_I64_SUM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanMemI64SumTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MEM_I64_SUM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffMemI64SumTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMemI64SumTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMemI64SumTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMemI64SumTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMemI64SumTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMemI64SumTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMemI64SumTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MEM_I64_SUM_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffMemI64SumTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffMemI64SumTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffMemI64SumTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffMemI64SumTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffMemI64SumTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanMemI64SumTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMemI64SumTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMemI64SumTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMemI64SumTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMemI64SumTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMemI64SumTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMemI64SumTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MEM_I64_SUM_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanMemI64SumTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanMemI64SumTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanMemI64SumTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanMemI64SumTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanMemI64SumTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_store_mem_i64_alignment(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_STORE_MEM_I64_ALIGNMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_store_mem_i64_alignment_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_STORE_MEM_I64_ALIGNMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_StoreMemI64_alignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1377,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1377,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1377,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest>::new_run_wasm64_test_run_wasm_liftoff_store_mem_i64_alignment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_store_mem_i64_alignment(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_STORE_MEM_I64_ALIGNMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_store_mem_i64_alignment_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_STORE_MEM_I64_ALIGNMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_StoreMemI64_alignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1377,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1377,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1377,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest>::new_run_wasm64_test_run_wasm_turbofan_store_mem_i64_alignment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_store_mem_i64_alignment(execution_tier: TestExecutionTier) {
    let written: isize = 0x12345678ABCD0011;
    let mut i: u8 = 0;
    while i <= 3 {
        {
            rt::object!(r = WasmRunner::<isize, isize>::construct(execution_tier));
            let memory = TestingModuleBuilder::add_memory_elems::<isize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                (WASM_PAGE_SIZE / size_of::<isize>()) as u32,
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
                        load_store_opcode_of(MachineType::Int64(), true) as u8,
                        i,
                        0,
                        EXPR_LOCAL_GET as u8,
                        0,
                    ] as *const [u8; 9] as *const u8,
                    __size: 9,
                },
            );
            TestingModuleBuilder::randomize_memory(WasmRunnerBase::builder(r as *mut WasmRunnerBase), 1111);
            TestingModuleBuilder::write_memory::<isize>(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                memory.add(0),
                0,
            );
            let _cmp = cmp_eq_impl_isize_isize(
                written,
                CommonWasmRunner::<isize, isize>::call_4(r as *mut CommonWasmRunner<isize, isize>, written),
            );
            rt::check!(_cmp, v8_fatal, c"kWritten == r.Call(kWritten)");
            let _cmp = cmp_eq_impl_isize_isize(
                written,
                TestingModuleBuilder::read_memory::<isize>(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    memory.add(0),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"kWritten == r.builder().ReadMemory(&memory[0])");
        }
        i += 1;
    }
}

impl RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_STORE_MEM_I64_ALIGNMENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_STORE_MEM_I64_ALIGNMENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_STORE_MEM_I64_ALIGNMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffStoreMemI64AlignmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_STORE_MEM_I64_ALIGNMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanStoreMemI64AlignmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64GlobalTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64GlobalTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_global(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GLOBAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_global_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GLOBAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64GlobalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Global".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1395,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1395,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1395,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64GlobalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64GlobalTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64GlobalTest>::new_run_wasm64_test_run_wasm_liftoff_i64_global_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64GlobalTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64GlobalTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_global(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GLOBAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_global_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GLOBAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64GlobalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Global".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1395,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1395,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1395,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64GlobalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64GlobalTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64GlobalTest>::new_run_wasm64_test_run_wasm_turbofan_i64_global_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_global(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<i32, i32>::construct(execution_tier));
    let global =
        TestingModuleBuilder::add_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), WASM_I64.to_value_type());
    // global = global + p0
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_GLOBAL_GET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_I64_S_CONVERT_I32 as u8,
                EXPR_I64_AND as u8,
                EXPR_GLOBAL_SET as u8,
                0,
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    );
    TestingModuleBuilder::write_global(WasmRunnerBase::builder(r as *mut WasmRunnerBase), global, {
        rt::local!(v = WasmValue::construct_from_isize(-1));
        *v
    });
    let mut i: i32 = 9;
    while i < 444444 {
        let global_val = WasmValue::to_i64(&TestingModuleBuilder::read_global(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            global,
        ));
        let expected = global_val & i as isize;
        CommonWasmRunner::<i32, i32>::call(r as *mut CommonWasmRunner<i32, i32>, i);
        let _cmp = cmp_eq_impl_isize_isize(
            expected,
            WasmValue::to_i64(&TestingModuleBuilder::read_global(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                global,
            )),
        );
        rt::check!(_cmp, v8_fatal, c"expected == r.builder().ReadGlobal(*global).to_i64()");
        i += 111111;
    }
}

impl RunWasm64TestRunWasmLiftoffI64GlobalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GLOBAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64GlobalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GLOBAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64GlobalTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GlobalTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GlobalTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GlobalTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GlobalTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GlobalTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64GlobalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_GLOBAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64GlobalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64GlobalTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64GlobalTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64GlobalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64GlobalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64GlobalTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GlobalTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GlobalTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GlobalTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GlobalTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GlobalTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64GlobalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_GLOBAL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64GlobalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64GlobalTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64GlobalTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64GlobalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64GlobalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64EqzTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64EqzTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_eqz(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_EQZ_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_eqz_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_EQZ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64EqzTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Eqz".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1414,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1414,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1414,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64EqzTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64EqzTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64EqzTest>::new_run_wasm64_test_run_wasm_liftoff_i64_eqz_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64EqzTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64EqzTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_eqz(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_EQZ_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_eqz_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_EQZ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64EqzTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Eqz".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1414,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1414,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1414,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64EqzTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64EqzTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64EqzTest>::new_run_wasm64_test_run_wasm_turbofan_i64_eqz_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_eqz(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner::<i32, isize>::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_I64_EQZ as u8] as *const [u8; 3] as *const u8,
            __size: 3,
        },
    );
    let range = ValueHelper::int64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let result: i32 = if i == 0 { 1 } else { 0 };
        check_eq!(
            result,
            CommonWasmRunner::<i32, isize>::call(r as *mut CommonWasmRunner<i32, isize>, i),
            c"result == r.Call(i)"
        );
    }
}

impl RunWasm64TestRunWasmLiftoffI64EqzTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_EQZ_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64EqzTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_EQZ_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64EqzTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64EqzTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64EqzTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64EqzTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64EqzTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64EqzTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64EqzTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_EQZ_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64EqzTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64EqzTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64EqzTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64EqzTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64EqzTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64EqzTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64EqzTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64EqzTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64EqzTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64EqzTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64EqzTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64EqzTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_EQZ_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64EqzTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64EqzTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64EqzTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64EqzTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64EqzTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64RorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64RorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_ror(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_ror_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64RorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Ror".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1424,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1424,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1424,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64RorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64RorTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64RorTest>::new_run_wasm64_test_run_wasm_liftoff_i64_ror_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64RorTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64RorTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_ror(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_ror_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ROR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64RorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Ror".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1424,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1424,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1424,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64RorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64RorTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64RorTest>::new_run_wasm64_test_run_wasm_turbofan_i64_ror_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_ror(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_ROR as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected = rotate_right64(i, j & 0x3F) as isize;
            let _cmp = cmp_eq_impl_isize_isize(
                expected,
                CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i as isize, j as isize),
            );
            rt::check!(_cmp, v8_fatal, c"expected == r.Call(i, j)");
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64RorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64RorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ROR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64RorTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RorTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RorTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RorTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RorTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RorTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ROR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64RorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64RorTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64RorTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64RorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64RorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64RorTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RorTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RorTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RorTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RorTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RorTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ROR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64RorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64RorTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64RorTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64RorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64RorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64RolTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffI64RolTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_rol(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ROL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_i64_rol_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ROL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffI64RolTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_I64Rol".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1436,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1436,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1436,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffI64RolTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffI64RolTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffI64RolTest>::new_run_wasm64_test_run_wasm_liftoff_i64_rol_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64RolTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanI64RolTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_i64_rol(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ROL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_i64_rol_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ROL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanI64RolTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_I64Rol".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1436,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1436,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1436,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanI64RolTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanI64RolTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanI64RolTest>::new_run_wasm64_test_run_wasm_turbofan_i64_rol_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_i64_rol(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunnerIsizeIsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_ROL as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let range = ValueHelper::uint64_vector();
    for i in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::uint64_vector();
        for j in rt::values(range_2.begin(), range_2.end()) {
            let expected = rotate_left64(i, j & 0x3F) as isize;
            let _cmp = cmp_eq_impl_isize_isize(
                expected,
                CommonWasmRunnerIsizeIsize::call_isize(r as *mut CommonWasmRunnerIsizeIsize, i as isize, j as isize),
            );
            rt::check!(_cmp, v8_fatal, c"expected == r.Call(i, j)");
        }
    }
}

impl RunWasm64TestRunWasmLiftoffI64RolTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ROL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanI64RolTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ROL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffI64RolTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RolTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RolTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RolTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RolTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RolTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffI64RolTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_I64_ROL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffI64RolTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffI64RolTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffI64RolTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffI64RolTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffI64RolTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanI64RolTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RolTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RolTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RolTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RolTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RolTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanI64RolTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_I64_ROL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanI64RolTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanI64RolTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanI64RolTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanI64RolTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanI64RolTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_store_mem_offset_oob_i64(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_STORE_MEM_OFFSET_OOB_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_store_mem_offset_oob_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_STORE_MEM_OFFSET_OOB_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_StoreMem_offset_oob_i64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1448,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1448,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1448,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test>::new_run_wasm64_test_run_wasm_liftoff_store_mem_offset_oob_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_store_mem_offset_oob_i64(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_STORE_MEM_OFFSET_OOB_I64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_store_mem_offset_oob_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_STORE_MEM_OFFSET_OOB_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_StoreMem_offset_oob_i64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1448,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1448,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1448,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test>::new_run_wasm64_test_run_wasm_turbofan_store_mem_offset_oob_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_store_mem_offset_oob_i64(execution_tier: TestExecutionTier) {
    let num_bytes = WASM_PAGE_SIZE;
    let mut m: usize = 0;
    while m < rt::len(MACHINE_TYPES.p()) {
        {
            rt::object!(r = WasmRunner::<i32, u32>::construct(execution_tier));
            let memory = TestingModuleBuilder::add_memory_elems_u8(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                num_bytes as u32,
                AddressType::I32,
            );
            TestingModuleBuilder::randomize_memory(
                WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                (1119 + m as i32) as u32,
            );
            WasmRunnerBase::build(
                r as *mut WasmRunnerBase,
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_LOCAL_GET as u8,
                        0,
                        EXPR_I32_CONST as u8,
                        0 & (1u8 << 7).wrapping_sub(1),
                        load_store_opcode_of(*(MACHINE_TYPES.p() as *const MachineType).add(m), false) as u8,
                        0,
                        0,
                        load_store_opcode_of(*(MACHINE_TYPES.p() as *const MachineType).add(m), true) as u8,
                        0,
                        8,
                        EXPR_I32_CONST as u8,
                        0 & (1u8 << 7).wrapping_sub(1),
                    ] as *const [u8; 12] as *const u8,
                    __size: 12,
                },
            );
            let memsize = (*(MACHINE_TYPES.p() as *const MachineType).add(m)).MemSize();
            let boundary = (WASM_PAGE_SIZE - 8 - memsize as usize) as u32;
            // in bounds.
            let _cmp = logging::cmp_eq_impl_i32(
                0,
                CommonWasmRunner::<i32, u32>::call(r as *mut CommonWasmRunner<i32, u32>, boundary),
            );
            rt::check!(_cmp, v8_fatal, c"0 == r.Call(boundary)");
            check_eq!(
                0,
                rt::memcmp(
                    memory.add(0) as *const rt::c_void,
                    memory.offset((8 + boundary) as isize) as *const rt::c_void,
                    memsize as usize
                ),
                c"0 == memcmp(&memory[0], &memory[8 + boundary], memsize)"
            );
            for offset in boundary + 1..boundary + 19 {
                // out of bounds.
                let _cmp = cmp_eq_impl_3(
                    0xDEADBEEF,
                    bit_cast::<i32, u32>(&CommonWasmRunner::<i32, u32>::call(
                        r as *mut CommonWasmRunner<i32, u32>,
                        offset,
                    )) & 0xFFFFFFFF,
                );
                rt::check!(_cmp, v8_fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(offset))) & 0xFFFFFFFF");
            }
        }
        m += 1;
    }
}

pub static MACHINE_TYPES: rt::Const<[MachineType; 10]> = rt::Const::new([
    MachineType { representation: MachineRepresentation::Word8, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word8, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word16, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Uint32 },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Uint64 },
    MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number },
]);

impl RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_STORE_MEM_OFFSET_OOB_I64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_STORE_MEM_OFFSET_OOB_I64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_STORE_MEM_OFFSET_OOB_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffStoreMemOffsetOobI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_STORE_MEM_OFFSET_OOB_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanStoreMemOffsetOobI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffStoreI64NarrowedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffStoreI64NarrowedTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_store_i64_narrowed(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_STORE_I64_NARROWED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_store_i64_narrowed_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_STORE_I64_NARROWED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffStoreI64NarrowedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Store_i64_narrowed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1477,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1477,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1477,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffStoreI64NarrowedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffStoreI64NarrowedTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffStoreI64NarrowedTest>::new_run_wasm64_test_run_wasm_liftoff_store_i64_narrowed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanStoreI64NarrowedTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanStoreI64NarrowedTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_store_i64_narrowed(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_STORE_I64_NARROWED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_store_i64_narrowed_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_STORE_I64_NARROWED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanStoreI64NarrowedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Store_i64_narrowed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1477,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1477,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1477,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanStoreI64NarrowedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanStoreI64NarrowedTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanStoreI64NarrowedTest>::new_run_wasm64_test_run_wasm_turbofan_store_i64_narrowed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_store_i64_narrowed(execution_tier: TestExecutionTier) {
    let mut stored_size_in_bytes: i32 = 0;
    for opcode in rt::values_in(RUN_WASM_STORE_I64_NARROWED_OPCODES.p()) {
        stored_size_in_bytes = stored_size_in_bytes.wrapping_mul(2).max(1);
        let bytes: i32 = 24;
        let mut expected_memory: [u8; 24] = [0; 24];
        rt::object!(r = WasmRunnerI32I32_2::construct(execution_tier));
        let memory = TestingModuleBuilder::add_memory_elems_u8(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            WASM_PAGE_SIZE as u32,
            AddressType::I32,
        );
        let pattern: usize = 0x0123456789abcdef;
        WasmRunnerBase::build(
            r as *mut WasmRunnerBase,
            initializer_list::<u8> {
                __begin: &[
                    /* index */ EXPR_LOCAL_GET as u8,
                    0,
                    /* value */ EXPR_LOCAL_GET as u8,
                    1,
                    opcode,
                    0,
                    /* store */ 0,
                    EXPR_I32_CONST as u8,
                    0 & (1u8 << 7).wrapping_sub(1),
                ] as *const [u8; 9] as *const u8,
                __size: 9,
            },
        ); // return value
        let mut i: i32 = 0;
        while i <= bytes.wrapping_sub(stored_size_in_bytes) {
            let pattern_2 = rotate_left64(pattern, (i % 64) as usize);
            CommonWasmRunnerI32I32_2::call(r as *mut CommonWasmRunnerI32I32_2, i, pattern_2 as isize);
            for b in 0..stored_size_in_bytes {
                *(&raw mut expected_memory as *mut u8).offset(i.wrapping_add(b) as isize) =
                    pattern_2.wrapping_shr(b.wrapping_mul(8) as u32) as u8;
            }
            for w in 0..bytes {
                let _cmp = cmp_eq_impl_2(
                    *(&raw mut expected_memory as *mut u8).offset(w as isize),
                    *memory.offset(w as isize),
                );
                rt::check!(_cmp, v8_fatal, c"expected_memory[w] == memory[w]");
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static RUN_WASM_STORE_I64_NARROWED_OPCODES: rt::Const<[u8; 4]> = rt::Const::new([
    EXPR_I64_STORE_MEM8 as u8,
    EXPR_I64_STORE_MEM16 as u8,
    EXPR_I64_STORE_MEM32 as u8,
    EXPR_I64_STORE_MEM as u8,
]);

impl RunWasm64TestRunWasmLiftoffStoreI64NarrowedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_STORE_I64_NARROWED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanStoreI64NarrowedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_STORE_I64_NARROWED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffStoreI64NarrowedTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreI64NarrowedTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreI64NarrowedTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreI64NarrowedTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreI64NarrowedTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreI64NarrowedTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffStoreI64NarrowedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_STORE_I64_NARROWED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffStoreI64NarrowedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffStoreI64NarrowedTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffStoreI64NarrowedTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffStoreI64NarrowedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffStoreI64NarrowedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanStoreI64NarrowedTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreI64NarrowedTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreI64NarrowedTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreI64NarrowedTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreI64NarrowedTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreI64NarrowedTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanStoreI64NarrowedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_STORE_I64_NARROWED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanStoreI64NarrowedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanStoreI64NarrowedTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanStoreI64NarrowedTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanStoreI64NarrowedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanStoreI64NarrowedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_unaligned_int64_load(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_UNALIGNED_INT64_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_unaligned_int64_load_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_UNALIGNED_INT64_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_UnalignedInt64Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1507,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1507,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1507,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest>::new_run_wasm64_test_run_wasm_liftoff_unaligned_int64_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_unaligned_int64_load(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_UNALIGNED_INT64_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_unaligned_int64_load_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_UNALIGNED_INT64_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_UnalignedInt64Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1507,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1507,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1507,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest>::new_run_wasm64_test_run_wasm_turbofan_unaligned_int64_load_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_unaligned_int64_load(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<usize>::construct(execution_tier));
    TestingModuleBuilder::add_memory_elems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<isize>()) as u32,
        AddressType::I32,
    );
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                load_store_opcode_of(MachineType::Int64(), false) as u8,
                3,
                0,
            ] as *const [u8; 5] as *const u8,
            __size: 5,
        },
    );
    CommonWasmRunner_3::<usize>::call(r as *mut CommonWasmRunner_3<usize>);
}

impl RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_UNALIGNED_INT64_LOAD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_UNALIGNED_INT64_LOAD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_UNALIGNED_INT64_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffUnalignedInt64LoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_UNALIGNED_INT64_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanUnalignedInt64LoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_unaligned_int64_store(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_UNALIGNED_INT64_STORE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_unaligned_int64_store_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_UNALIGNED_INT64_STORE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_UnalignedInt64Store".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1514,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1514,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1514,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest>::new_run_wasm64_test_run_wasm_liftoff_unaligned_int64_store_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_unaligned_int64_store(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_UNALIGNED_INT64_STORE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_unaligned_int64_store_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_UNALIGNED_INT64_STORE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_UnalignedInt64Store".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1514,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1514,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1514,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest>::new_run_wasm64_test_run_wasm_turbofan_unaligned_int64_store_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_unaligned_int64_store(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
    TestingModuleBuilder::add_memory_elems::<usize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<isize>()) as u32,
        AddressType::I32,
    );
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_I64_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                load_store_opcode_of(MachineType::Int64(), true) as u8,
                3,
                0,
                EXPR_I32_CONST as u8,
                12 & (1u8 << 7).wrapping_sub(1),
            ] as *const [u8; 9] as *const u8,
            __size: 9,
        },
    );
    CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>);
}

impl RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_UNALIGNED_INT64_STORE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_UNALIGNED_INT64_STORE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_UNALIGNED_INT64_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTestVtable {
        destroy: RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffUnalignedInt64StoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest),
    pub setup:
        unsafe fn(*mut RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_UNALIGNED_INT64_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTestVtable {
        destroy: RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanUnalignedInt64StoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn compile_call_indirect_many(tier: TestExecutionTier, param: ValueType) {
    // Make sure we don't run out of registers when compiling indirect calls
    // with many many parameters.
    let sigs = rt::room!(TestSignatures);
    for num_params in 0..40u8 {
        rt::object!(r = WasmRunner_2::<()>::construct(tier));
        let sig = TestSignatures::many(
            WasmRunnerBase::zone(r as *mut WasmRunnerBase),
            WASM_VOID.base.to_value_type(),
            param,
            num_params as i32,
        );
        TestingModuleBuilder::add_signature(WasmRunnerBase::builder(r as *mut WasmRunnerBase), sig);
        TestingModuleBuilder::add_signature(WasmRunnerBase::builder(r as *mut WasmRunnerBase), sig);
        TestingModuleBuilder::add_indirect_function_table(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            std::ptr::null::<u16>(),
            0,
            WASM_FUNC_REF.base.to_value_type(),
        );
        let t = WasmRunnerBase::new_function_function_sig(r as *mut WasmRunnerBase, sig, std::ptr::null::<i8>());
        rt::scoped!(VectorWasmType, code = VectorWasmType::new());
        for p in 0..num_params {
            let mut buf: [u8; 2] = [EXPR_LOCAL_GET as u8, p];
            for __i in 0..size_of::<[u8; 2]>() {
                VectorWasmType::push_back_3(&raw mut code, *(&raw mut buf as *mut u8).add(__i));
            }
        }
        add_code!(&raw mut code, EXPR_I32_CONST as u8, 0);
        add_code!(&raw mut code, EXPR_CALL_INDIRECT as u8, 1, 0);
        WasmFunctionCompiler::build_vector(t, vector_of::<VectorWasmType, u8>(&raw mut code).to_u8_vector());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_compile_wasm_call_indirect_many_i64(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_COMPILE_WASM_CALL_INDIRECT_MANY_I64_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_compile_wasm_call_indirect_many_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_COMPILE_WASM_CALL_INDIRECT_MANY_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Compile_Wasm_CallIndirect_Many_i64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1548,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1548,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test>::new_run_wasm64_test_run_wasm_liftoff_compile_wasm_call_indirect_many_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test {
    pub unsafe fn test_body(this: *mut Self) {
        run_wasm_compile_wasm_call_indirect_many_i64(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_COMPILE_WASM_CALL_INDIRECT_MANY_I64_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_compile_wasm_call_indirect_many_i64_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_COMPILE_WASM_CALL_INDIRECT_MANY_I64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Compile_Wasm_CallIndirect_Many_i64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1548,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1548,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1548,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test>::new_run_wasm64_test_run_wasm_turbofan_compile_wasm_call_indirect_many_i64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_compile_wasm_call_indirect_many_i64(execution_tier: TestExecutionTier) {
    compile_call_indirect_many(execution_tier, WASM_I64.to_value_type());
}

impl RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_COMPILE_WASM_CALL_INDIRECT_MANY_I64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_COMPILE_WASM_CALL_INDIRECT_MANY_I64_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test),
    pub setup: unsafe fn(
        *mut RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_COMPILE_WASM_CALL_INDIRECT_MANY_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffCompileWasmCallIndirectManyI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test),
    pub setup: unsafe fn(
        *mut RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_COMPILE_WASM_CALL_INDIRECT_MANY_I64_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanCompileWasmCallIndirectManyI64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_wasm_mixed_call_n(execution_tier: TestExecutionTier, start: i32) {
    let expected: i32 = 6333;
    let elem_size: i32 = 8;
    let num_params = (rt::len(RUN_WASM_MIXED_CALL_N_MIXED.p()) as i32).wrapping_sub(start);
    for which in 0..num_params {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"Run_WasmMixedCall_N".as_ptr()));
        rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
        TestingModuleBuilder::add_memory(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            WASM_PAGE_SIZE as u32,
            StrongAlias::<SharedFlagTag, bool>::from_move(false),
            AddressType::I32,
            optional::<usize>::new_2(),
        );
        let memtypes = (RUN_WASM_MIXED_CALL_N_MIXED.p() as *mut MachineType).offset(start as isize);
        let result = *memtypes.offset(which as isize);
        // =========================================================================
        // Build the selector function.
        // =========================================================================
        let mut b = SignatureBuilderFunctionSig::new(zone, 1, num_params as usize);
        SignatureBuilderFunctionSig::add_return(&raw mut b, ValueType::for_(result));
        for i in 0..num_params {
            SignatureBuilderFunctionSig::add_param(&raw mut b, ValueType::for_(*memtypes.offset(i as isize)));
        }
        let f = WasmRunnerBase::new_function_function_sig(
            r as *mut WasmRunnerBase,
            SignatureBuilderFunctionSig::get(&raw const b),
            std::ptr::null::<i8>(),
        );
        WasmFunctionCompiler::build(
            f,
            initializer_list::<u8> {
                __begin: &[EXPR_LOCAL_GET as u8, which as u8] as *const [u8; 2] as *const u8,
                __size: 2,
            },
        );
        // =========================================================================
        // Build the calling function.
        // =========================================================================
        rt::scoped!(VectorWasmType, code = VectorWasmType::new());
        // Load the arguments.
        for i in 0..num_params {
            let offset = (i + 1).wrapping_mul(elem_size);
            let mut buf: [u8; 6] = [
                EXPR_I32_CONST as u8,
                ((offset & ((1 << 7) - 1)) | 0x80) as u8,
                ((offset >> 7) & ((1 << 7) - 1)) as u8,
                load_store_opcode_of(*memtypes.offset(i as isize), false) as u8,
                0,
                0,
            ];
            for __i in 0..size_of::<[u8; 6]>() {
                VectorWasmType::push_back_3(&raw mut code, *(&raw mut buf as *mut u8).add(__i));
            }
        }
        // Call the selector function.
        add_code!(&raw mut code, EXPR_CALL_FUNCTION as u8, WasmFunctionCompiler::function_index(f) as u8);
        // Store the result in a local.
        let local_index = WasmRunnerBase::allocate_local(r as *mut WasmRunnerBase, ValueType::for_(result));
        add_code!(&raw mut code, EXPR_LOCAL_SET as u8, local_index);
        // Store the result in memory.
        {
            let mut buf: [u8; 7] = [
                EXPR_I32_CONST as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                EXPR_LOCAL_GET as u8,
                local_index,
                load_store_opcode_of(result, true) as u8,
                0,
                0,
            ];
            for __i in 0..size_of::<[u8; 7]>() {
                VectorWasmType::push_back_3(&raw mut code, *(&raw mut buf as *mut u8).add(__i));
            }
        }
        // Return the expected value.
        add_code!(
            &raw mut code,
            EXPR_I32_CONST as u8,
            ((expected & ((1 << 7) - 1)) | 0x80) as u8,
            ((expected >> 7) & ((1 << 7) - 1)) as u8
        );
        WasmRunnerBase::build_str(
            r as *mut WasmRunnerBase,
            VectorWasmType::index(&raw mut code, 0),
            VectorWasmType::index(&raw mut code, 0).add(VectorWasmType::size(&raw const code)),
        );
        // Run the code.
        for _ in 0..10i32 {
            TestingModuleBuilder::randomize_memory(WasmRunnerBase::builder(r as *mut WasmRunnerBase), 88);
            check_eq!(
                expected,
                CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>),
                c"kExpected == r.Call()"
            );
            let size = result.MemSize() as i32;
            for i in 0..size {
                let base = (which + 1).wrapping_mul(elem_size);
                let expected_2 = TestingModuleBuilder::raw_mem_at(
                    WasmRunnerBase::builder(r as *mut WasmRunnerBase),
                    base.wrapping_add(i),
                );
                let actual = TestingModuleBuilder::raw_mem_at(WasmRunnerBase::builder(r as *mut WasmRunnerBase), i);
                let _cmp = cmp_eq_impl_2(expected_2, actual);
                rt::check!(_cmp, v8_fatal, c"expected == actual");
            }
        }
    }
}

pub static RUN_WASM_MIXED_CALL_N_MIXED: rt::Global<[MachineType; 14]> = rt::Global::new([
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 },
    MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Float32, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Float64, semantic: MachineSemantic::Number },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word64, semantic: MachineSemantic::Int64 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
    MachineType { representation: MachineRepresentation::Word32, semantic: MachineSemantic::Int32 },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffMixedCallI64_0Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffMixedCallI64_0Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_mixed_call_i64_0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_mixed_call_i64_0_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffMixedCallI64_0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_MixedCall_i64_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1626,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1626,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1626,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffMixedCallI64_0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffMixedCallI64_0Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffMixedCallI64_0Test>::new_run_wasm64_test_run_wasm_liftoff_mixed_call_i64_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanMixedCallI64_0Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanMixedCallI64_0Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_mixed_call_i64_0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_0_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_mixed_call_i64_0_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_0_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanMixedCallI64_0Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_MixedCall_i64_0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1626,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1626,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1626,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanMixedCallI64_0Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanMixedCallI64_0Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanMixedCallI64_0Test>::new_run_wasm64_test_run_wasm_turbofan_mixed_call_i64_0_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_mixed_call_i64_0(execution_tier: TestExecutionTier) { run_wasm_mixed_call_n(execution_tier, 0); }

impl RunWasm64TestRunWasmLiftoffMixedCallI64_0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_0_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanMixedCallI64_0Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_0_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffMixedCallI64_0TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_0Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_0Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_0Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_0Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_0Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffMixedCallI64_0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffMixedCallI64_0TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffMixedCallI64_0Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffMixedCallI64_0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffMixedCallI64_0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanMixedCallI64_0TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_0Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_0Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_0Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_0Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_0Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanMixedCallI64_0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanMixedCallI64_0TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanMixedCallI64_0Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanMixedCallI64_0Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanMixedCallI64_0Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffMixedCallI64_1Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffMixedCallI64_1Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_mixed_call_i64_1(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_mixed_call_i64_1_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffMixedCallI64_1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_MixedCall_i64_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1627,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1627,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1627,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffMixedCallI64_1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffMixedCallI64_1Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffMixedCallI64_1Test>::new_run_wasm64_test_run_wasm_liftoff_mixed_call_i64_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanMixedCallI64_1Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanMixedCallI64_1Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_mixed_call_i64_1(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_mixed_call_i64_1_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanMixedCallI64_1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_MixedCall_i64_1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1627,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1627,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1627,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanMixedCallI64_1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanMixedCallI64_1Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanMixedCallI64_1Test>::new_run_wasm64_test_run_wasm_turbofan_mixed_call_i64_1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_mixed_call_i64_1(execution_tier: TestExecutionTier) { run_wasm_mixed_call_n(execution_tier, 1); }

impl RunWasm64TestRunWasmLiftoffMixedCallI64_1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanMixedCallI64_1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffMixedCallI64_1TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_1Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_1Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_1Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_1Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_1Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffMixedCallI64_1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffMixedCallI64_1TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffMixedCallI64_1Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffMixedCallI64_1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffMixedCallI64_1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanMixedCallI64_1TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_1Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_1Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_1Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_1Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_1Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_1_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanMixedCallI64_1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanMixedCallI64_1TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanMixedCallI64_1Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanMixedCallI64_1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanMixedCallI64_1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffMixedCallI64_2Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffMixedCallI64_2Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_mixed_call_i64_2(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_mixed_call_i64_2_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffMixedCallI64_2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_MixedCall_i64_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1628,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1628,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1628,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffMixedCallI64_2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffMixedCallI64_2Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffMixedCallI64_2Test>::new_run_wasm64_test_run_wasm_liftoff_mixed_call_i64_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanMixedCallI64_2Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanMixedCallI64_2Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_mixed_call_i64_2(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_mixed_call_i64_2_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanMixedCallI64_2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_MixedCall_i64_2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1628,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1628,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1628,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanMixedCallI64_2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanMixedCallI64_2Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanMixedCallI64_2Test>::new_run_wasm64_test_run_wasm_turbofan_mixed_call_i64_2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_mixed_call_i64_2(execution_tier: TestExecutionTier) { run_wasm_mixed_call_n(execution_tier, 2); }

impl RunWasm64TestRunWasmLiftoffMixedCallI64_2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanMixedCallI64_2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffMixedCallI64_2TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_2Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_2Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_2Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_2Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_2Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffMixedCallI64_2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffMixedCallI64_2TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffMixedCallI64_2Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffMixedCallI64_2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffMixedCallI64_2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanMixedCallI64_2TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_2Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_2Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_2Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_2Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_2Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_2_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanMixedCallI64_2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanMixedCallI64_2TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanMixedCallI64_2Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanMixedCallI64_2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanMixedCallI64_2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffMixedCallI64_3Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffMixedCallI64_3Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_mixed_call_i64_3(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_mixed_call_i64_3_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffMixedCallI64_3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_MixedCall_i64_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1629,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1629,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1629,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffMixedCallI64_3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffMixedCallI64_3Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffMixedCallI64_3Test>::new_run_wasm64_test_run_wasm_liftoff_mixed_call_i64_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanMixedCallI64_3Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanMixedCallI64_3Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_mixed_call_i64_3(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_mixed_call_i64_3_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanMixedCallI64_3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_MixedCall_i64_3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1629,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1629,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1629,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanMixedCallI64_3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanMixedCallI64_3Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanMixedCallI64_3Test>::new_run_wasm64_test_run_wasm_turbofan_mixed_call_i64_3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_mixed_call_i64_3(execution_tier: TestExecutionTier) { run_wasm_mixed_call_n(execution_tier, 3); }

impl RunWasm64TestRunWasmLiftoffMixedCallI64_3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanMixedCallI64_3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffMixedCallI64_3TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_3Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_3Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_3Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_3Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_3Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffMixedCallI64_3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_MIXED_CALL_I64_3_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffMixedCallI64_3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffMixedCallI64_3TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffMixedCallI64_3Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffMixedCallI64_3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffMixedCallI64_3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanMixedCallI64_3TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_3Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_3Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_3Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_3Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_3Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanMixedCallI64_3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_MIXED_CALL_I64_3_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanMixedCallI64_3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanMixedCallI64_3TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanMixedCallI64_3Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanMixedCallI64_3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanMixedCallI64_3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffRegress5874Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffRegress5874Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_regress5874(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESS5874_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_regress5874_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESS5874_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffRegress5874Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Regress5874".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1631,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1631,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1631,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffRegress5874Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffRegress5874Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffRegress5874Test>::new_run_wasm64_test_run_wasm_liftoff_regress5874_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanRegress5874Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanRegress5874Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_regress5874(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESS5874_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_regress5874_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESS5874_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanRegress5874Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Regress5874".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1631,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1631,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1631,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanRegress5874Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanRegress5874Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanRegress5874Test>::new_run_wasm64_test_run_wasm_turbofan_regress5874_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_regress5874(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner_2::<i32>::construct(execution_tier));
    TestingModuleBuilder::add_memory_elems::<isize>(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        (WASM_PAGE_SIZE / size_of::<isize>()) as u32,
        AddressType::I32,
    );
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I64_CONST as u8,
                /* -- */ 0,
                /* -- */ EXPR_I32_CONVERT_I64 as u8,
                EXPR_I64_CONST as u8,
                /* -- */ 0,
                EXPR_I64_STORE_MEM as u8,
                3,
                /* -- */ 0,
                EXPR_I32_CONST as u8,
                0,
            ] as *const [u8; 10] as *const u8,
            __size: 10,
        },
    ); // --
    CommonWasmRunner_3::<i32>::call(r as *mut CommonWasmRunner_3<i32>);
}

impl RunWasm64TestRunWasmLiftoffRegress5874Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESS5874_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanRegress5874Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESS5874_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffRegress5874TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5874Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5874Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5874Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5874Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5874Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegress5874Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESS5874_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffRegress5874TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffRegress5874TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffRegress5874Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffRegress5874Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffRegress5874Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanRegress5874TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5874Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5874Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5874Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5874Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5874Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegress5874Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESS5874_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanRegress5874TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanRegress5874TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanRegress5874Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanRegress5874Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanRegress5874Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffRegression6858Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmLiftoffRegression6858Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_regression_6858(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESSION_6858_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_liftoff_regression_6858_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESSION_6858_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmLiftoffRegression6858Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmLiftoff_Regression_6858".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1644,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1644,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1644,
            ),
            UniquePtrRunWasm64TestRunWasmLiftoffRegression6858Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmLiftoffRegression6858Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmLiftoffRegression6858Test>::new_run_wasm64_test_run_wasm_liftoff_regression_6858_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanRegression6858Test {
    pub base: WasmExecutionTestBase,
}

impl RunWasm64TestRunWasmTurbofanRegression6858Test {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_regression_6858(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESSION_6858_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm64_test_run_wasm_turbofan_regression_6858_test_test_info() {
    *RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESSION_6858_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunWasm64TestRunWasmTurbofanRegression6858Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunWasm64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RunWasmTurbofan_Regression_6858".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1644,
                );
                t_2.live()
            },
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1644,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-64-unittest.cc".as_ptr(),
                1644,
            ),
            UniquePtrRunWasm64TestRunWasmTurbofanRegression6858Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunWasm64TestRunWasmTurbofanRegression6858Test>>(TestFactoryImplVtable::<RunWasm64TestRunWasmTurbofanRegression6858Test>::new_run_wasm64_test_run_wasm_turbofan_regression_6858_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_regression_6858(execution_tier: TestExecutionTier) {
    // WasmRunner with 5 params and returns, which is the maximum.
    rt::object!(r = WasmRunnerIsizeIsizeIsize::construct(execution_tier));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_DIV_S as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    let dividend: isize = 15;
    let divisor: isize = 0;
    let filler: isize = 34;
    check_trap64!(&CommonWasmRunnerIsizeIsizeIsize::call(r as *mut CommonWasmRunnerIsizeIsizeIsize, dividend, divisor, filler, filler), c"0xDEADBEEFDEADBEEF == (base::bit_cast<uint64_t>(r.Call(dividend, divisor, filler, filler))) & 0xFFFFFFFFFFFFFFFF");
}

impl RunWasm64TestRunWasmLiftoffRegression6858Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESSION6858_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasm64TestRunWasmTurbofanRegression6858Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESSION6858_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmLiftoffRegression6858TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegression6858Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegression6858Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegression6858Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegression6858Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegression6858Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmLiftoffRegression6858Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_LIFTOFF_REGRESSION6858_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmLiftoffRegression6858TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmLiftoffRegression6858TestVtable {
        destroy: RunWasm64TestRunWasmLiftoffRegression6858Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmLiftoffRegression6858Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmLiftoffRegression6858Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasm64TestRunWasmTurbofanRegression6858TestVtable {
    pub destroy: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegression6858Test),
    pub delete: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegression6858Test),
    pub set_up: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegression6858Test),
    pub tear_down: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegression6858Test),
    pub test_body: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegression6858Test),
    pub setup: unsafe fn(*mut RunWasm64TestRunWasmTurbofanRegression6858Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM64_TEST_RUN_WASM_TURBOFAN_REGRESSION6858_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasm64TestRunWasmTurbofanRegression6858TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasm64TestRunWasmTurbofanRegression6858TestVtable {
        destroy: RunWasm64TestRunWasmTurbofanRegression6858Test::destroy,
        delete: |p0| unsafe {
            RunWasm64TestRunWasmTurbofanRegression6858Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasm64TestRunWasmTurbofanRegression6858Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
