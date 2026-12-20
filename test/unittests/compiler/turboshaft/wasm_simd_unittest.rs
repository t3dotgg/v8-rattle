// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/wasm-simd-unittest.cc

use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrWasmSimdTestAddPairwiseMulI8DotTest, UniquePtrWasmSimdTestAlmostPairwiseF32x4AddReduceTest,
    UniquePtrWasmSimdTestAlmostUpperToLowerI16x8AddReduceTest,
    UniquePtrWasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest,
    UniquePtrWasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest,
    UniquePtrWasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest,
    UniquePtrWasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest,
    UniquePtrWasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest,
    UniquePtrWasmSimdTestPairwiseF32x4AddReduceTest,
    UniquePtrWasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest,
    UniquePtrWasmSimdTestSimd128ConstantValueNumberingTest, UniquePtrWasmSimdTestSimd128ShuffleValueNumberingTest,
    UniquePtrWasmSimdTestSimd256ConstantValueNumberingTest,
    UniquePtrWasmSimdTestSimd256Extract128LaneConstantFoldingTest, UniquePtrWasmSimdTestSingleExtMulI8DotTest,
    UniquePtrWasmSimdTestUpperToLowerF32x4AddReduceTest, UniquePtrWasmSimdTestUpperToLowerI32x4AddReduceTest,
    allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::common::globals::{SIMD128_SIZE, SIMD256_SIZE};
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitterVariableReducer, ReducerBase};
use crate::src::compiler::turboshaft::index::{Any, ConstOrVWord32, V, WordWithBits};
use crate::src::compiler::turboshaft::operations::{
    Opcode, OperationT, Simd128BinopOpKind, Simd128ConstantOp, Simd128ExtractLaneOpKind, Simd128ShuffleOpKind,
    Simd128SplatOpKind, Simd128UnaryOpKind, Simd256BinopOpKind,
};
use crate::src::objects::objects::Object;
use crate::test_::unittests::compiler::turboshaft::call_runtime_unittest::Call;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{CapturedOperation, ReducerTest, TestInstance};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_simd_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest {
    pub base: ReducerTest,
}

impl WasmSimdTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) = &raw const WASM_SIMD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTest),
    pub delete: unsafe fn(*mut WasmSimdTest),
    pub set_up: unsafe fn(*mut WasmSimdTest),
    pub tear_down: unsafe fn(*mut WasmSimdTest),
    pub test_body: unsafe fn(*mut WasmSimdTest),
    pub setup: unsafe fn(*mut WasmSimdTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_VTABLE: rt::Const<(rt::VTable<WasmSimdTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestVtable {
        destroy: WasmSimdTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestUpperToLowerF32x4AddReduceTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestUpperToLowerF32x4AddReduceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<WasmSimdTestUpperToLowerF32x4AddReduceTestTestBodyClosure>(
                this as *mut ReducerTest,
                1,
                &WasmSimdTestUpperToLowerF32x4AddReduceTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        TestInstance::run_dead_code_elimination_reducer(test);
        // We can only match pairwise fp operations.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestUpperToLowerF32x4AddReduceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UpperToLowerF32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                26,
            ),
            UniquePtrWasmSimdTestUpperToLowerF32x4AddReduceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSimdTestUpperToLowerF32x4AddReduceTest>>(TestFactoryImplVtable::<WasmSimdTestUpperToLowerF32x4AddReduceTest>::new_wasm_simd_test_upper_to_lower_f32x4_add_reduce_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestUpperToLowerF32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestUpperToLowerF32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let splat_kind = Simd128SplatOpKind::F32x4;
        let add_kind = Simd128BinopOpKind::F32x4Add;
        let extract_kind = Simd128ExtractLaneOpKind::F32x4;
        let shuffle_kind = Simd128ShuffleOpKind::I8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_splat(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Any>::from_v_float32(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::float32_constant_f32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    1.0f64 as f32,
                ),
            ),
            splat_kind,
        );
        let first_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_shuffle(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            input,
            shuffle_kind,
            UPPER_TO_LOWER_1.p() as *const u8,
        );
        let first_add = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            first_shuffle,
            add_kind,
        );
        let second_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_shuffle(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            first_add,
            first_add,
            shuffle_kind,
            UPPER_TO_LOWER_2.p() as *const u8,
        );
        let second_add = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            first_add,
            second_shuffle,
            add_kind,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_extract_lane(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                second_add,
                extract_kind,
                0,
            )
            .base,
        );
    }
}

pub static UPPER_TO_LOWER_1: rt::Const<[u8; 16]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 0, 0, 0, 0, 0, 0, 0, 0]);

pub static UPPER_TO_LOWER_2: rt::Const<[u8; 16]> = rt::Const::new([4, 5, 6, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

impl WasmSimdTestUpperToLowerF32x4AddReduceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_UPPER_TO_LOWER_F32X4_ADD_REDUCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestUpperToLowerF32x4AddReduceTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestUpperToLowerF32x4AddReduceTest),
    pub delete: unsafe fn(*mut WasmSimdTestUpperToLowerF32x4AddReduceTest),
    pub set_up: unsafe fn(*mut WasmSimdTestUpperToLowerF32x4AddReduceTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestUpperToLowerF32x4AddReduceTest),
    pub test_body: unsafe fn(*mut WasmSimdTestUpperToLowerF32x4AddReduceTest),
    pub setup: unsafe fn(*mut WasmSimdTestUpperToLowerF32x4AddReduceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_UPPER_TO_LOWER_F32X4_ADD_REDUCE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestUpperToLowerF32x4AddReduceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestUpperToLowerF32x4AddReduceTestVtable {
        destroy: WasmSimdTestUpperToLowerF32x4AddReduceTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestUpperToLowerF32x4AddReduceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestUpperToLowerF32x4AddReduceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestUpperToLowerF32x4AddReduceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestUpperToLowerF32x4AddReduceTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestTestBodyClosure>(
                this as *mut ReducerTest,
                1,
                &WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        TestInstance::run_dead_code_elimination_reducer(test);
        // The first shuffle is not the one we're looking for.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_SIMD_TEST_ALMOST_UPPER_TO_LOWER_I16X8_ADD_REDUCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_almost_upper_to_lower_i16x8_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_ALMOST_UPPER_TO_LOWER_I16X8_ADD_REDUCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestAlmostUpperToLowerI16x8AddReduceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AlmostUpperToLowerI16x8AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                54,
            ),
            UniquePtrWasmSimdTestAlmostUpperToLowerI16x8AddReduceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest>>(TestFactoryImplVtable::<WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest>::new_wasm_simd_test_almost_upper_to_lower_i16x8_add_reduce_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let splat_kind = Simd128SplatOpKind::I16x8;
        let add_kind = Simd128BinopOpKind::I16x8Add;
        let extract_kind = Simd128ExtractLaneOpKind::I16x8U;
        let shuffle_kind = Simd128ShuffleOpKind::I8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_splat(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Any>::from_v_object(TestInstance::get_parameter::<Object>(asm, 0)),
            splat_kind,
        );
        let first_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_shuffle(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            input,
            shuffle_kind,
            ALMOST_UPPER_TO_LOWER_1.p() as *const u8,
        );
        let first_add = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            first_shuffle,
            add_kind,
        );
        let second_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_shuffle(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            first_add,
            first_add,
            shuffle_kind,
            TEST_BODY_UPPER_TO_LOWER_2.p() as *const u8,
        );
        let second_add = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            first_add,
            second_shuffle,
            add_kind,
        );
        let third_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_shuffle(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            second_add,
            second_add,
            shuffle_kind,
            UPPER_TO_LOWER_3.p() as *const u8,
        );
        let third_add = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            second_add,
            third_shuffle,
            add_kind,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_extract_lane(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                third_add,
                extract_kind,
                0,
            )
            .base,
        );
    }
}

pub static ALMOST_UPPER_TO_LOWER_1: rt::Const<[u8; 16]> =
    rt::Const::new([0, 0, 8, 9, 10, 11, 12, 13, 14, 15, 0, 0, 0, 0, 0, 0]);

pub static TEST_BODY_UPPER_TO_LOWER_2: rt::Const<[u8; 16]> =
    rt::Const::new([4, 5, 6, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

pub static UPPER_TO_LOWER_3: rt::Const<[u8; 16]> = rt::Const::new([2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

impl WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_ALMOST_UPPER_TO_LOWER_I16X8_ADD_REDUCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest),
    pub delete: unsafe fn(*mut WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest),
    pub set_up: unsafe fn(*mut WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest),
    pub test_body: unsafe fn(*mut WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest),
    pub setup: unsafe fn(*mut WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_ALMOST_UPPER_TO_LOWER_I16X8_ADD_REDUCE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestVtable {
        destroy: WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestUpperToLowerI32x4AddReduceTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestUpperToLowerI32x4AddReduceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<WasmSimdTestUpperToLowerI32x4AddReduceTestTestBodyClosure>(
                this as *mut ReducerTest,
                1,
                &WasmSimdTestUpperToLowerI32x4AddReduceTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        TestInstance::run_dead_code_elimination_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_SIMD_TEST_UPPER_TO_LOWER_I32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_upper_to_lower_i32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_UPPER_TO_LOWER_I32X4_ADD_REDUCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestUpperToLowerI32x4AddReduceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UpperToLowerI32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrWasmSimdTestUpperToLowerI32x4AddReduceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSimdTestUpperToLowerI32x4AddReduceTest>>(TestFactoryImplVtable::<WasmSimdTestUpperToLowerI32x4AddReduceTest>::new_wasm_simd_test_upper_to_lower_i32x4_add_reduce_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestUpperToLowerI32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestUpperToLowerI32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let splat_kind = Simd128SplatOpKind::I32x4;
        let add_kind = Simd128BinopOpKind::I32x4Add;
        let extract_kind = Simd128ExtractLaneOpKind::I32x4;
        let shuffle_kind = Simd128ShuffleOpKind::I8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_splat(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Any>::from_v_object(TestInstance::get_parameter::<Object>(asm, 0)),
            splat_kind,
        );
        let first_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_shuffle(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            input,
            shuffle_kind,
            TEST_BODY_UPPER_TO_LOWER_1.p() as *const u8,
        );
        let first_add = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            first_shuffle,
            add_kind,
        );
        let second_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_shuffle(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            first_add,
            first_add,
            shuffle_kind,
            WASM_SIMD_TEST_UPPER_TO_LOWER_I32X4_ADD_REDUCE_TEST_TEST_BODY_UPPER_TO_LOWER_2.p() as *const u8,
        );
        let second_add = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            first_add,
            second_shuffle,
            add_kind,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_extract_lane(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                second_add,
                extract_kind,
                0,
            )
            .base,
        );
    }
}

pub static TEST_BODY_UPPER_TO_LOWER_1: rt::Const<[u8; 16]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 0, 0, 0, 0, 0, 0, 0, 0]);

pub static WASM_SIMD_TEST_UPPER_TO_LOWER_I32X4_ADD_REDUCE_TEST_TEST_BODY_UPPER_TO_LOWER_2: rt::Const<[u8; 16]> =
    rt::Const::new([4, 5, 6, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

impl WasmSimdTestUpperToLowerI32x4AddReduceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_UPPER_TO_LOWER_I32X4_ADD_REDUCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestUpperToLowerI32x4AddReduceTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestUpperToLowerI32x4AddReduceTest),
    pub delete: unsafe fn(*mut WasmSimdTestUpperToLowerI32x4AddReduceTest),
    pub set_up: unsafe fn(*mut WasmSimdTestUpperToLowerI32x4AddReduceTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestUpperToLowerI32x4AddReduceTest),
    pub test_body: unsafe fn(*mut WasmSimdTestUpperToLowerI32x4AddReduceTest),
    pub setup: unsafe fn(*mut WasmSimdTestUpperToLowerI32x4AddReduceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_UPPER_TO_LOWER_I32X4_ADD_REDUCE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestUpperToLowerI32x4AddReduceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestUpperToLowerI32x4AddReduceTestVtable {
        destroy: WasmSimdTestUpperToLowerI32x4AddReduceTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestUpperToLowerI32x4AddReduceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestUpperToLowerI32x4AddReduceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestUpperToLowerI32x4AddReduceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestUpperToLowerI32x4AddReduceTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestPairwiseF32x4AddReduceTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestPairwiseF32x4AddReduceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<WasmSimdTestPairwiseF32x4AddReduceTestTestBodyClosure>(
                this as *mut ReducerTest,
                1,
                &WasmSimdTestPairwiseF32x4AddReduceTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        TestInstance::run_dead_code_elimination_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_SIMD_TEST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_pairwise_f32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestPairwiseF32x4AddReduceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PairwiseF32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    123,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                123,
            ),
            UniquePtrWasmSimdTestPairwiseF32x4AddReduceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSimdTestPairwiseF32x4AddReduceTest>>(TestFactoryImplVtable::<WasmSimdTestPairwiseF32x4AddReduceTest>::new_wasm_simd_test_pairwise_f32x4_add_reduce_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestPairwiseF32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestPairwiseF32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let splat_kind = Simd128SplatOpKind::F32x4;
        let add_kind = Simd128BinopOpKind::F32x4Add;
        let extract_kind = Simd128ExtractLaneOpKind::F32x4;
        let shuffle_kind = Simd128ShuffleOpKind::I8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_splat(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Any>::from_v_float32(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::float32_constant_f32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    1.0f64 as f32,
                ),
            ),
            splat_kind,
        );
        let first_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_shuffle(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            input,
            shuffle_kind,
            WASM_SIMD_TEST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_BODY_UPPER_TO_LOWER_1.p() as *const u8,
        );
        let first_add = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            first_shuffle,
            add_kind,
        );
        let second_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_shuffle(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            first_add,
            first_add,
            shuffle_kind,
            WASM_SIMD_TEST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_BODY_UPPER_TO_LOWER_2.p() as *const u8,
        );
        let second_add = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            first_add,
            second_shuffle,
            add_kind,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_extract_lane(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                second_add,
                extract_kind,
                0,
            )
            .base,
        );
    }
}

pub static WASM_SIMD_TEST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_BODY_UPPER_TO_LOWER_1: rt::Const<[u8; 16]> =
    rt::Const::new([4, 5, 6, 7, 0, 0, 0, 0, 12, 13, 14, 15, 0, 0, 0, 0]);

pub static WASM_SIMD_TEST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_BODY_UPPER_TO_LOWER_2: rt::Const<[u8; 16]> =
    rt::Const::new([8, 9, 10, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

impl WasmSimdTestPairwiseF32x4AddReduceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_PAIRWISE_F32X4_ADD_REDUCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestPairwiseF32x4AddReduceTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestPairwiseF32x4AddReduceTest),
    pub delete: unsafe fn(*mut WasmSimdTestPairwiseF32x4AddReduceTest),
    pub set_up: unsafe fn(*mut WasmSimdTestPairwiseF32x4AddReduceTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestPairwiseF32x4AddReduceTest),
    pub test_body: unsafe fn(*mut WasmSimdTestPairwiseF32x4AddReduceTest),
    pub setup: unsafe fn(*mut WasmSimdTestPairwiseF32x4AddReduceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_PAIRWISE_F32X4_ADD_REDUCE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestPairwiseF32x4AddReduceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestPairwiseF32x4AddReduceTestVtable {
        destroy: WasmSimdTestPairwiseF32x4AddReduceTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestPairwiseF32x4AddReduceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestPairwiseF32x4AddReduceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestPairwiseF32x4AddReduceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestPairwiseF32x4AddReduceTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestAlmostPairwiseF32x4AddReduceTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestAlmostPairwiseF32x4AddReduceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<WasmSimdTestAlmostPairwiseF32x4AddReduceTestTestBodyClosure>(
                this as *mut ReducerTest,
                1,
                &WasmSimdTestAlmostPairwiseF32x4AddReduceTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        TestInstance::run_dead_code_elimination_reducer(test);
        // There's an additional addition.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_SIMD_TEST_ALMOST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_almost_pairwise_f32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_ALMOST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestAlmostPairwiseF32x4AddReduceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AlmostPairwiseF32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrWasmSimdTestAlmostPairwiseF32x4AddReduceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSimdTestAlmostPairwiseF32x4AddReduceTest>>(TestFactoryImplVtable::<WasmSimdTestAlmostPairwiseF32x4AddReduceTest>::new_wasm_simd_test_almost_pairwise_f32x4_add_reduce_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestAlmostPairwiseF32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestAlmostPairwiseF32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let splat_kind = Simd128SplatOpKind::F32x4;
        let add_kind = Simd128BinopOpKind::F32x4Add;
        let extract_kind = Simd128ExtractLaneOpKind::F32x4;
        let shuffle_kind = Simd128ShuffleOpKind::I8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_splat(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Any>::from_v_float32(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::float32_constant_f32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    1.0f64 as f32,
                ),
            ),
            splat_kind,
        );
        let first_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_shuffle(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            input,
            shuffle_kind,
            WASM_SIMD_TEST_ALMOST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_BODY_UPPER_TO_LOWER_1.p() as *const u8,
        );
        let first_add = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            first_shuffle,
            add_kind,
        );
        let second_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_shuffle(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            first_add,
            first_add,
            shuffle_kind,
            WASM_SIMD_TEST_ALMOST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_BODY_UPPER_TO_LOWER_2.p() as *const u8,
        );
        let tricksy_add = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            first_add,
            first_add,
            add_kind,
        );
        let second_add = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            tricksy_add,
            second_shuffle,
            add_kind,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_extract_lane(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                second_add,
                extract_kind,
                0,
            )
            .base,
        );
    }
}

pub static WASM_SIMD_TEST_ALMOST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_BODY_UPPER_TO_LOWER_1: rt::Const<[u8; 16]> =
    rt::Const::new([4, 5, 6, 7, 0, 0, 0, 0, 12, 13, 14, 15, 0, 0, 0, 0]);

pub static WASM_SIMD_TEST_ALMOST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_BODY_UPPER_TO_LOWER_2: rt::Const<[u8; 16]> =
    rt::Const::new([8, 9, 10, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

impl WasmSimdTestAlmostPairwiseF32x4AddReduceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_ALMOST_PAIRWISE_F32X4_ADD_REDUCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestAlmostPairwiseF32x4AddReduceTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestAlmostPairwiseF32x4AddReduceTest),
    pub delete: unsafe fn(*mut WasmSimdTestAlmostPairwiseF32x4AddReduceTest),
    pub set_up: unsafe fn(*mut WasmSimdTestAlmostPairwiseF32x4AddReduceTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestAlmostPairwiseF32x4AddReduceTest),
    pub test_body: unsafe fn(*mut WasmSimdTestAlmostPairwiseF32x4AddReduceTest),
    pub setup: unsafe fn(*mut WasmSimdTestAlmostPairwiseF32x4AddReduceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_ALMOST_PAIRWISE_F32X4_ADD_REDUCE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestAlmostPairwiseF32x4AddReduceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestAlmostPairwiseF32x4AddReduceTestVtable {
        destroy: WasmSimdTestAlmostPairwiseF32x4AddReduceTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestAlmostPairwiseF32x4AddReduceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestAlmostPairwiseF32x4AddReduceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestAlmostPairwiseF32x4AddReduceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestAlmostPairwiseF32x4AddReduceTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSingleExtMulI8DotTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestSingleExtMulI8DotTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut converts = array::<Simd128UnaryOpKind, 4> {
            __elems: [
                Simd128UnaryOpKind::I16x8SConvertI8x16Low,
                Simd128UnaryOpKind::I16x8SConvertI8x16High,
                Simd128UnaryOpKind::I16x8UConvertI8x16Low,
                Simd128UnaryOpKind::I16x8UConvertI8x16High,
            ],
        };
        for mut unop_kind in rt::values(
            array::<Simd128UnaryOpKind, 4>::begin(&raw mut converts).__i,
            array::<Simd128UnaryOpKind, 4>::end(&raw mut converts).__i,
        ) {
            rt::object!(
                TestInstance,
                test = ReducerTest::create_from_graph::<WasmSimdTestSingleExtMulI8DotTestTestBodyClosure>(
                    this as *mut ReducerTest,
                    1,
                    &WasmSimdTestSingleExtMulI8DotTestTestBodyClosure { unop_kind: &raw mut unop_kind }
                )
            );
            TestInstance::run_instruction_selection_normalization_reducer(test);
            TestInstance::run_dead_code_elimination_reducer(test);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"test.CountOp(Opcode::kSimd128Unary)".as_ptr(),
                    c"2u".as_ptr(),
                    &TestInstance::count_op(test, Opcode::Simd128Unary),
                    &2,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            213,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"test.CountOp(Opcode::kSimd128Binop)".as_ptr(),
                    c"1u".as_ptr(),
                    &TestInstance::count_op(test, Opcode::Simd128Binop),
                    &1,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            214,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
        }
    }
}

pub static WASM_SIMD_TEST_SINGLE_EXT_MUL_I8_DOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_single_ext_mul_i8_dot_test_test_info() {
    *WASM_SIMD_TEST_SINGLE_EXT_MUL_I8_DOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestSingleExtMulI8DotTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SingleExtMulI8Dot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                188,
            ),
            UniquePtrWasmSimdTestSingleExtMulI8DotTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSimdTestSingleExtMulI8DotTest>>(TestFactoryImplVtable::<WasmSimdTestSingleExtMulI8DotTest>::new_wasm_simd_test_single_ext_mul_i8_dot_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSingleExtMulI8DotTestTestBodyClosure {
    pub unop_kind: *mut Simd128UnaryOpKind,
}

impl WasmSimdTestSingleExtMulI8DotTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let splat_kind = Simd128SplatOpKind::I8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_splat(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    16,
                ),
            ),
            splat_kind,
        );
        let left = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_unary(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            *(*this).unop_kind,
        );
        let right = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_unary(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            *(*this).unop_kind,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                left,
                right,
                Simd128BinopOpKind::I32x4DotI16x8S,
            )
            .base,
        );
    }
}

impl WasmSimdTestSingleExtMulI8DotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_SINGLE_EXT_MUL_I8_DOT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSingleExtMulI8DotTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestSingleExtMulI8DotTest),
    pub delete: unsafe fn(*mut WasmSimdTestSingleExtMulI8DotTest),
    pub set_up: unsafe fn(*mut WasmSimdTestSingleExtMulI8DotTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestSingleExtMulI8DotTest),
    pub test_body: unsafe fn(*mut WasmSimdTestSingleExtMulI8DotTest),
    pub setup: unsafe fn(*mut WasmSimdTestSingleExtMulI8DotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_SINGLE_EXT_MUL_I8_DOT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestSingleExtMulI8DotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestSingleExtMulI8DotTestVtable {
        destroy: WasmSimdTestSingleExtMulI8DotTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestSingleExtMulI8DotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestSingleExtMulI8DotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestSingleExtMulI8DotTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestSingleExtMulI8DotTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestAddPairwiseMulI8DotTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestAddPairwiseMulI8DotTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<WasmSimdTestAddPairwiseMulI8DotTestTestBodyClosure>(
                this as *mut ReducerTest,
                1,
                &WasmSimdTestAddPairwiseMulI8DotTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_instruction_selection_normalization_reducer(test);
        TestInstance::run_dead_code_elimination_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Unary)".as_ptr(),
                c"2u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128Unary),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Binop)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128Binop),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_SIMD_TEST_ADD_PAIRWISE_MUL_I8_DOT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_add_pairwise_mul_i8_dot_test_test_info() {
    *WASM_SIMD_TEST_ADD_PAIRWISE_MUL_I8_DOT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestAddPairwiseMulI8DotTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddPairwiseMulI8Dot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    219,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                219,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                219,
            ),
            UniquePtrWasmSimdTestAddPairwiseMulI8DotTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSimdTestAddPairwiseMulI8DotTest>>(TestFactoryImplVtable::<WasmSimdTestAddPairwiseMulI8DotTest>::new_wasm_simd_test_add_pairwise_mul_i8_dot_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestAddPairwiseMulI8DotTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestAddPairwiseMulI8DotTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let splat_kind = Simd128SplatOpKind::I8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_splat(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    16,
                ),
            ),
            splat_kind,
        );
        let left = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_unary(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            Simd128UnaryOpKind::I16x8SConvertI8x16Low,
        );
        let right = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_unary(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            Simd128UnaryOpKind::I16x8UConvertI8x16High,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                left,
                right,
                Simd128BinopOpKind::I32x4DotI16x8S,
            )
            .base,
        );
    }
}

impl WasmSimdTestAddPairwiseMulI8DotTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_ADD_PAIRWISE_MUL_I8_DOT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestAddPairwiseMulI8DotTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestAddPairwiseMulI8DotTest),
    pub delete: unsafe fn(*mut WasmSimdTestAddPairwiseMulI8DotTest),
    pub set_up: unsafe fn(*mut WasmSimdTestAddPairwiseMulI8DotTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestAddPairwiseMulI8DotTest),
    pub test_body: unsafe fn(*mut WasmSimdTestAddPairwiseMulI8DotTest),
    pub setup: unsafe fn(*mut WasmSimdTestAddPairwiseMulI8DotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_ADD_PAIRWISE_MUL_I8_DOT_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestAddPairwiseMulI8DotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestAddPairwiseMulI8DotTestVtable {
        destroy: WasmSimdTestAddPairwiseMulI8DotTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestAddPairwiseMulI8DotTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestAddPairwiseMulI8DotTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestAddPairwiseMulI8DotTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestAddPairwiseMulI8DotTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd256Extract128LaneConstantFoldingTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestSimd256Extract128LaneConstantFoldingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<WasmSimdTestSimd256Extract128LaneConstantFoldingTestTestBodyClosure>(
                this as *mut ReducerTest,
                0,
                &WasmSimdTestSimd256Extract128LaneConstantFoldingTestTestBodyClosure { _empty: 0 }
            )
        );
        // Running MachineOptimizationReduce to optimize the Extract.
        TestInstance::run_machine_optimization_reducer(test);
        // Running an empty phase to remove the unused operations.
        TestInstance::run(test);
        // The simd256_constant and the Extract should have been eliminated.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd256Constant)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd256Constant),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        324,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd256Extract128Lane)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd256Extract128Lane),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        // Testing that `low` and `high` have the right value.
        let actual_low: *const u8 = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"low".as_ptr(), rt::zeroed!(allocator<i8>));
            array::<u8, 16>::data_const(
                &raw const (*CapturedOperation::get_as::<
                    Simd128ConstantOp,
                    { OperationT::<Simd128ConstantOp>::OPCODE as u8 },
                >(TestInstance::get_capture(test, t.live())))
                .value,
            )
        };
        let actual_high: *const u8 = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"high".as_ptr(), rt::zeroed!(allocator<i8>));
            array::<u8, 16>::data_const(
                &raw const (*CapturedOperation::get_as::<
                    Simd128ConstantOp,
                    { OperationT::<Simd128ConstantOp>::OPCODE as u8 },
                >(TestInstance::get_capture(test, t.live())))
                .value,
            )
        };
        for i in 0..SIMD128_SIZE {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u8, u8>(
                    &raw mut gtest_ar,
                    c"expected_low[i]".as_ptr(),
                    c"actual_low[i]".as_ptr(),
                    (EXPECTED_LOW.p() as *const u8).offset(i as isize),
                    actual_low.offset(i as isize),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            339,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u8, u8>(
                    &raw mut gtest_ar,
                    c"expected_high[i]".as_ptr(),
                    c"actual_high[i]".as_ptr(),
                    (EXPECTED_HIGH.p() as *const u8).offset(i as isize),
                    actual_high.offset(i as isize),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            340,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
        }
    }
}

pub static WASM_SIMD_TEST_SIMD256_EXTRACT128_LANE_CONSTANT_FOLDING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_simd256_extract128_lane_constant_folding_test_test_info() {
    *WASM_SIMD_TEST_SIMD256_EXTRACT128_LANE_CONSTANT_FOLDING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestSimd256Extract128LaneConstantFoldingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Simd256Extract128Lane_ConstantFolding".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    300,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                300,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                300,
            ),
            UniquePtrWasmSimdTestSimd256Extract128LaneConstantFoldingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSimdTestSimd256Extract128LaneConstantFoldingTest>>(TestFactoryImplVtable::<WasmSimdTestSimd256Extract128LaneConstantFoldingTest>::new_wasm_simd_test_simd256_extract128_lane_constant_folding_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd256Extract128LaneConstantFoldingTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestSimd256Extract128LaneConstantFoldingTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let simd256_cst = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd256_constant(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            TEST_BODY_CST.p() as *const u8,
        );
        let low = V::<WordWithBits<128>>::from_op_index(
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd256_extract128_lane(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                simd256_cst,
                0,
            ),
        );
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"low".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::capture_v::<WordWithBits<128>>(asm, low, t.live());
        }
        let high = V::<WordWithBits<128>>::from_op_index(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd256_extract128_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            simd256_cst,
            1,
        ));
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"high".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::capture_v::<WordWithBits<128>>(asm, high, t.live());
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                high,
                low,
                Simd128BinopOpKind::F16x8Add,
            )
            .base,
        );
    }
}

pub static TEST_BODY_CST: rt::Const<[u8; SIMD256_SIZE as usize]> = rt::Const::new([
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30,
    31,
]);

/// Testing that `low` and `high` have the right value.
pub static EXPECTED_LOW: rt::Const<[u8; SIMD128_SIZE as usize]> =
    rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);

pub static EXPECTED_HIGH: rt::Const<[u8; SIMD128_SIZE as usize]> =
    rt::Const::new([16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31]);

impl WasmSimdTestSimd256Extract128LaneConstantFoldingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_SIMD256_EXTRACT128_LANE_CONSTANT_FOLDING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd256Extract128LaneConstantFoldingTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestSimd256Extract128LaneConstantFoldingTest),
    pub delete: unsafe fn(*mut WasmSimdTestSimd256Extract128LaneConstantFoldingTest),
    pub set_up: unsafe fn(*mut WasmSimdTestSimd256Extract128LaneConstantFoldingTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestSimd256Extract128LaneConstantFoldingTest),
    pub test_body: unsafe fn(*mut WasmSimdTestSimd256Extract128LaneConstantFoldingTest),
    pub setup:
        unsafe fn(*mut WasmSimdTestSimd256Extract128LaneConstantFoldingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_SIMD256_EXTRACT128_LANE_CONSTANT_FOLDING_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestSimd256Extract128LaneConstantFoldingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestSimd256Extract128LaneConstantFoldingTestVtable {
        destroy: WasmSimdTestSimd256Extract128LaneConstantFoldingTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestSimd256Extract128LaneConstantFoldingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestSimd256Extract128LaneConstantFoldingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestSimd256Extract128LaneConstantFoldingTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestSimd256Extract128LaneConstantFoldingTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_is_wasm::<
                WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestTestBodyClosure { _empty: 0 },
                true
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        TestInstance::run_dead_code_elimination_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128ExtractLane)".as_ptr(),
                c"4u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128ExtractLane),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        377,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_SIMD_TEST_OPTIMIZATION_CASE_ASYMMETRICAL_I32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_optimization_case_asymmetrical_i32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_OPTIMIZATION_CASE_ASYMMETRICAL_I32X4_ADD_REDUCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OptimizationCaseAsymmetricalI32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    346,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                346,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                346,
            ),
            UniquePtrWasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest>,
                >(TestFactoryImplVtable::<
                    WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest,
                >::new_wasm_simd_test_optimization_case_asymmetrical_i32x4_add_reduce_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let splat_kind = Simd128SplatOpKind::I32x4;
        let extract_kind = Simd128ExtractLaneOpKind::I32x4;
        // Testing graph like (i.3 ADD (i.2 ADD (i.1 ADD i.0)))
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_splat(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    9,
                ),
            ),
            splat_kind,
        );
        let extract1 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            0,
        ));
        let extract2 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            1,
        ));
        let extract3 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            2,
        ));
        let extract4 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            3,
        ));
        let add1 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(extract1),
            ConstOrVWord32::from_v(extract2),
        );
        let add2 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(add1),
            ConstOrVWord32::from_v(extract3),
        );
        let add3 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(add2),
            ConstOrVWord32::from_v(extract4),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            add3.base,
        );
    }
}

impl WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_OPTIMIZATION_CASE_ASYMMETRICAL_I32X4_ADD_REDUCE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest),
    pub delete: unsafe fn(*mut WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest),
    pub set_up: unsafe fn(*mut WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest),
    pub test_body: unsafe fn(*mut WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest),
    pub setup: unsafe fn(
        *mut WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_OPTIMIZATION_CASE_ASYMMETRICAL_I32X4_ADD_REDUCE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestVtable {
        destroy: WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_is_wasm::<
                WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestTestBodyClosure { _empty: 0 },
                true
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        TestInstance::run_dead_code_elimination_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128ExtractLane)".as_ptr(),
                c"4u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128ExtractLane),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        412,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_SIMD_TEST_OPTIMIZATION_CASE_SYMMETRICAL_I32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_optimization_case_symmetrical_i32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_OPTIMIZATION_CASE_SYMMETRICAL_I32X4_ADD_REDUCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OptimizationCaseSymmetricalI32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    381,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                381,
            ),
            UniquePtrWasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest>,
                >(TestFactoryImplVtable::<
                    WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest,
                >::new_wasm_simd_test_optimization_case_symmetrical_i32x4_add_reduce_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let splat_kind = Simd128SplatOpKind::I32x4;
        let extract_kind = Simd128ExtractLaneOpKind::I32x4;
        // Testing graph like ((i.3 ADD i.2) ADD (i.1 ADD i.0)))
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_splat(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    9,
                ),
            ),
            splat_kind,
        );
        let extract1 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            0,
        ));
        let extract2 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            1,
        ));
        let extract3 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            2,
        ));
        let extract4 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            3,
        ));
        let add1 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(extract1),
            ConstOrVWord32::from_v(extract2),
        );
        let add2 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(extract3),
            ConstOrVWord32::from_v(extract4),
        );
        let add3 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(add1),
            ConstOrVWord32::from_v(add2),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            add3.base,
        );
    }
}

impl WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_OPTIMIZATION_CASE_SYMMETRICAL_I32X4_ADD_REDUCE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest),
    pub delete: unsafe fn(*mut WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest),
    pub set_up: unsafe fn(*mut WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest),
    pub test_body: unsafe fn(*mut WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest),
    pub setup:
        unsafe fn(*mut WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_OPTIMIZATION_CASE_SYMMETRICAL_I32X4_ADD_REDUCE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestVtable {
        destroy: WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_is_wasm::<
                WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestTestBodyClosure { _empty: 0 },
                true
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        TestInstance::run_dead_code_elimination_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        447,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_SIMD_TEST_FAILURE_CASE_DUPLICATE_INPUTS_I32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_failure_case_duplicate_inputs_i32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_FAILURE_CASE_DUPLICATE_INPUTS_I32X4_ADD_REDUCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FailureCaseDuplicateInputsI32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    416,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                416,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                416,
            ),
            UniquePtrWasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest>>(TestFactoryImplVtable::<WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest>::new_wasm_simd_test_failure_case_duplicate_inputs_i32x4_add_reduce_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let splat_kind = Simd128SplatOpKind::I32x4;
        let extract_kind = Simd128ExtractLaneOpKind::I32x4;
        // Testing graph like (i.0 ADD (i.0 ADD (i.0 ADD i.0)))
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_splat(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    9,
                ),
            ),
            splat_kind,
        );
        let extract1 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            0,
        ));
        let extract2 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            0,
        ));
        let extract3 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            0,
        ));
        let extract4 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            0,
        ));
        let add1 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(extract1),
            ConstOrVWord32::from_v(extract2),
        );
        let add2 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(add1),
            ConstOrVWord32::from_v(extract3),
        );
        let add3 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(add2),
            ConstOrVWord32::from_v(extract4),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            add3.base,
        );
    }
}

impl WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_FAILURE_CASE_DUPLICATE_INPUTS_I32X4_ADD_REDUCE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest),
    pub delete: unsafe fn(*mut WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest),
    pub set_up: unsafe fn(*mut WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest),
    pub test_body: unsafe fn(*mut WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest),
    pub setup:
        unsafe fn(*mut WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_FAILURE_CASE_DUPLICATE_INPUTS_I32X4_ADD_REDUCE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestVtable {
        destroy: WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_is_wasm::<
                WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestTestBodyClosure { _empty: 0 },
                true
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        TestInstance::run_dead_code_elimination_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        483,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_SIMD_TEST_FAILURE_CASE_DUPLICATE_INPUTS2_I32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_failure_case_duplicate_inputs2_i32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_FAILURE_CASE_DUPLICATE_INPUTS2_I32X4_ADD_REDUCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FailureCaseDuplicateInputs2I32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    451,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                451,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                451,
            ),
            UniquePtrWasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest>,
                >(TestFactoryImplVtable::<
                    WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest,
                >::new_wasm_simd_test_failure_case_duplicate_inputs2_i32x4_add_reduce_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let splat_kind = Simd128SplatOpKind::I32x4;
        let extract_kind = Simd128ExtractLaneOpKind::I32x4;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_splat(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    9,
                ),
            ),
            splat_kind,
        );
        let extract1 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            0,
        ));
        let extract2 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            1,
        ));
        let extract3 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            2,
        ));
        let extract4 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            extract_kind,
            3,
        ));
        let add1 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(extract3),
            ConstOrVWord32::from_v(extract4),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(extract3),
            ConstOrVWord32::from_v(extract3),
        );
        let add2 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(extract2),
            ConstOrVWord32::from_v(extract1),
        );
        let add3 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(extract2),
            ConstOrVWord32::from_v(add1),
        );
        let add4 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(add2),
            ConstOrVWord32::from_v(add3),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            add4.base,
        );
    }
}

impl WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_FAILURE_CASE_DUPLICATE_INPUTS2_I32X4_ADD_REDUCE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest),
    pub delete: unsafe fn(*mut WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest),
    pub set_up: unsafe fn(*mut WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest),
    pub test_body: unsafe fn(*mut WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest),
    pub setup:
        unsafe fn(*mut WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_FAILURE_CASE_DUPLICATE_INPUTS2_I32X4_ADD_REDUCE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestVtable {
        destroy: WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph_with_is_wasm::<
                WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestTestBodyClosure { _empty: 0 },
                true
            )
        );
        TestInstance::run_machine_optimization_reducer(test);
        TestInstance::run_dead_code_elimination_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        519,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_SIMD_TEST_FAILURE_CASE_MIXED_INPUTS_I32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_failure_case_mixed_inputs_i32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_FAILURE_CASE_MIXED_INPUTS_I32X4_ADD_REDUCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FailureCaseMixedInputsI32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    487,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                487,
            ),
            UniquePtrWasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest>>(TestFactoryImplVtable::<WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest>::new_wasm_simd_test_failure_case_mixed_inputs_i32x4_add_reduce_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let splat_kind = Simd128SplatOpKind::I32x4;
        let extract_kind = Simd128ExtractLaneOpKind::I32x4;
        // Testing graph like (i.3 ADD (i.2 ADD (j.1 ADD j.0)))
        let input1 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_splat(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    9,
                ),
            ),
            splat_kind,
        );
        let input2 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_splat(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Any>::from_v_word32_word_with_bits(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    9,
                ),
            ),
            splat_kind,
        );
        let extract1 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input1,
            extract_kind,
            0,
        ));
        let extract2 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input1,
            extract_kind,
            1,
        ));
        let extract3 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input2,
            extract_kind,
            2,
        ));
        let extract4 = V::<WordWithBits<32>>::cast::<Any>(AssemblerOpInterface::<
            ReducerBase<GraphEmitterVariableReducer>,
        >::simd128_extract_lane(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input2,
            extract_kind,
            3,
        ));
        let add1 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(extract1),
            ConstOrVWord32::from_v(extract2),
        );
        let add2 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(add1),
            ConstOrVWord32::from_v(extract3),
        );
        let add3 = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_add(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            ConstOrVWord32::from_v(add2),
            ConstOrVWord32::from_v(extract4),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            add3.base,
        );
    }
}

impl WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_FAILURE_CASE_MIXED_INPUTS_I32X4_ADD_REDUCE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest),
    pub delete: unsafe fn(*mut WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest),
    pub set_up: unsafe fn(*mut WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest),
    pub test_body: unsafe fn(*mut WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest),
    pub setup:
        unsafe fn(*mut WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_FAILURE_CASE_MIXED_INPUTS_I32X4_ADD_REDUCE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestVtable {
        destroy: WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestTestBodyClosure::call(this, asm)
    }
}

// GVN has to see through the member arrays of {Simd128ConstantOp},
// {Simd128ShuffleOp} and {Simd256ConstantOp}.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd128ConstantValueNumberingTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestSimd128ConstantValueNumberingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<WasmSimdTestSimd128ConstantValueNumberingTestTestBodyClosure>(
                this as *mut ReducerTest,
                1,
                &WasmSimdTestSimd128ConstantValueNumberingTestTestBodyClosure { _empty: 0 }
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Constant)".as_ptr(),
                c"2u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128Constant),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        535,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        TestInstance::run_value_numbering_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Constant)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128Constant),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        537,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_simd128_constant_value_numbering_test_test_info() {
    *WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestSimd128ConstantValueNumberingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Simd128ConstantValueNumbering".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    526,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                526,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                526,
            ),
            UniquePtrWasmSimdTestSimd128ConstantValueNumberingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSimdTestSimd128ConstantValueNumberingTest>>(TestFactoryImplVtable::<WasmSimdTestSimd128ConstantValueNumberingTest>::new_wasm_simd_test_simd128_constant_value_numbering_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd128ConstantValueNumberingTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestSimd128ConstantValueNumberingTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_constant(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            TEST_BODY_VALUE.p() as *const u8,
        );
        let b = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_constant(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            TEST_BODY_VALUE.p() as *const u8,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                a,
                b,
                Simd128BinopOpKind::S128Xor,
            )
            .base,
        );
    }
}

pub static TEST_BODY_VALUE: rt::Const<[u8; 16]> =
    rt::Const::new([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);

impl WasmSimdTestSimd128ConstantValueNumberingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_TEST_VTABLE.0.0.slots as *const rt::Table;
        // GVN has to see through the member arrays of {Simd128ConstantOp},
        // {Simd128ShuffleOp} and {Simd256ConstantOp}.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd128ConstantValueNumberingTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestSimd128ConstantValueNumberingTest),
    pub delete: unsafe fn(*mut WasmSimdTestSimd128ConstantValueNumberingTest),
    pub set_up: unsafe fn(*mut WasmSimdTestSimd128ConstantValueNumberingTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestSimd128ConstantValueNumberingTest),
    pub test_body: unsafe fn(*mut WasmSimdTestSimd128ConstantValueNumberingTest),
    pub setup: unsafe fn(*mut WasmSimdTestSimd128ConstantValueNumberingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestSimd128ConstantValueNumberingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestSimd128ConstantValueNumberingTestVtable {
        destroy: WasmSimdTestSimd128ConstantValueNumberingTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestSimd128ConstantValueNumberingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestSimd128ConstantValueNumberingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestSimd128ConstantValueNumberingTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestSimd128ConstantValueNumberingTestTestBodyClosure::call(this, asm)
    }
}

/// Counterpart to the test above: distinct constants must not collapse.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_value_numbering_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Constant)".as_ptr(),
                c"2u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128Constant),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        554,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_DISTINCT_VALUES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_simd128_constant_value_numbering_distinct_values_test_test_info() {
    *WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_DISTINCT_VALUES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Simd128ConstantValueNumberingDistinctValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    541,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                541,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                541,
            ),
            UniquePtrWasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest>,
                >(TestFactoryImplVtable::<
                    WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest,
                >::new_wasm_simd_test_simd128_constant_value_numbering_distinct_values_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        // Differs from {kValue} in the last byte only.
        let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_constant(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_DISTINCT_VALUES_TEST_TEST_BODY_VALUE.p() as *const u8,
        );
        let b = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_constant(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            TEST_BODY_OTHER.p() as *const u8,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                a,
                b,
                Simd128BinopOpKind::S128Xor,
            )
            .base,
        );
    }
}

pub static WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_DISTINCT_VALUES_TEST_TEST_BODY_VALUE: rt::Const<[u8; 16]> =
    rt::Const::new([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);

/// Differs from {kValue} in the last byte only.
pub static TEST_BODY_OTHER: rt::Const<[u8; 16]> =
    rt::Const::new([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17]);

impl WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_DISTINCT_VALUES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Counterpart to the test above: distinct constants must not collapse.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest),
    pub delete: unsafe fn(*mut WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest),
    pub set_up: unsafe fn(*mut WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest),
    pub test_body: unsafe fn(*mut WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest),
    pub setup: unsafe fn(
        *mut WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_DISTINCT_VALUES_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestVtable {
        destroy: WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd128ShuffleValueNumberingTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestSimd128ShuffleValueNumberingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<WasmSimdTestSimd128ShuffleValueNumberingTestTestBodyClosure>(
                this as *mut ReducerTest,
                1,
                &WasmSimdTestSimd128ShuffleValueNumberingTestTestBodyClosure { _empty: 0 }
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Shuffle)".as_ptr(),
                c"3u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128Shuffle),
                &3,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        574,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        TestInstance::run_value_numbering_reducer(test);
        // {a} and {b} collapse; {c} has a different shuffle and stays.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Shuffle)".as_ptr(),
                c"2u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd128Shuffle),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        577,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_SIMD_TEST_SIMD128_SHUFFLE_VALUE_NUMBERING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_simd128_shuffle_value_numbering_test_test_info() {
    *WASM_SIMD_TEST_SIMD128_SHUFFLE_VALUE_NUMBERING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestSimd128ShuffleValueNumberingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Simd128ShuffleValueNumbering".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    557,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                557,
            ),
            UniquePtrWasmSimdTestSimd128ShuffleValueNumberingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSimdTestSimd128ShuffleValueNumberingTest>>(TestFactoryImplVtable::<WasmSimdTestSimd128ShuffleValueNumberingTest>::new_wasm_simd_test_simd128_shuffle_value_numbering_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd128ShuffleValueNumberingTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestSimd128ShuffleValueNumberingTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        // Differs in the first byte, which selects from the second operand.
        let shuffle_kind = Simd128ShuffleOpKind::I8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_splat(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            V::<Any>::from_v_float32(
                AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::float32_constant_f32(
                    &raw mut (*TestInstance::call(asm)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                    1.0f64 as f32,
                ),
            ),
            Simd128SplatOpKind::F32x4,
        );
        let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_shuffle(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            input,
            shuffle_kind,
            TEST_BODY_SHUFFLE.p() as *const u8,
        );
        let b = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_shuffle(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            input,
            shuffle_kind,
            TEST_BODY_SHUFFLE.p() as *const u8,
        );
        let c = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_shuffle(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            input,
            input,
            shuffle_kind,
            WASM_SIMD_TEST_SIMD128_SHUFFLE_VALUE_NUMBERING_TEST_TEST_BODY_OTHER.p() as *const u8,
        );
        let ab = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            a,
            b,
            Simd128BinopOpKind::S128Xor,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd128_binop(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                ab,
                c,
                Simd128BinopOpKind::S128Xor,
            )
            .base,
        );
    }
}

pub static TEST_BODY_SHUFFLE: rt::Const<[u8; 16]> =
    rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);

/// Differs in the first byte, which selects from the second operand.
pub static WASM_SIMD_TEST_SIMD128_SHUFFLE_VALUE_NUMBERING_TEST_TEST_BODY_OTHER: rt::Const<[u8; 16]> =
    rt::Const::new([16, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);

impl WasmSimdTestSimd128ShuffleValueNumberingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_SIMD128_SHUFFLE_VALUE_NUMBERING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd128ShuffleValueNumberingTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestSimd128ShuffleValueNumberingTest),
    pub delete: unsafe fn(*mut WasmSimdTestSimd128ShuffleValueNumberingTest),
    pub set_up: unsafe fn(*mut WasmSimdTestSimd128ShuffleValueNumberingTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestSimd128ShuffleValueNumberingTest),
    pub test_body: unsafe fn(*mut WasmSimdTestSimd128ShuffleValueNumberingTest),
    pub setup: unsafe fn(*mut WasmSimdTestSimd128ShuffleValueNumberingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_SIMD128_SHUFFLE_VALUE_NUMBERING_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestSimd128ShuffleValueNumberingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestSimd128ShuffleValueNumberingTestVtable {
        destroy: WasmSimdTestSimd128ShuffleValueNumberingTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestSimd128ShuffleValueNumberingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestSimd128ShuffleValueNumberingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestSimd128ShuffleValueNumberingTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestSimd128ShuffleValueNumberingTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd256ConstantValueNumberingTest {
    pub base: WasmSimdTest,
}

impl WasmSimdTestSimd256ConstantValueNumberingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<WasmSimdTestSimd256ConstantValueNumberingTestTestBodyClosure>(
                this as *mut ReducerTest,
                1,
                &WasmSimdTestSimd256ConstantValueNumberingTestTestBodyClosure { _empty: 0 }
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd256Constant)".as_ptr(),
                c"2u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd256Constant),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        591,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        TestInstance::run_value_numbering_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd256Constant)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Simd256Constant),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        593,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
    }
}

pub static WASM_SIMD_TEST_SIMD256_CONSTANT_VALUE_NUMBERING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_simd256_constant_value_numbering_test_test_info() {
    *WASM_SIMD_TEST_SIMD256_CONSTANT_VALUE_NUMBERING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmSimdTestSimd256ConstantValueNumberingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Simd256ConstantValueNumbering".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    581,
                );
                t_2.live()
            },
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                581,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                581,
            ),
            UniquePtrWasmSimdTestSimd256ConstantValueNumberingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmSimdTestSimd256ConstantValueNumberingTest>>(TestFactoryImplVtable::<WasmSimdTestSimd256ConstantValueNumberingTest>::new_wasm_simd_test_simd256_constant_value_numbering_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd256ConstantValueNumberingTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestSimd256ConstantValueNumberingTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let a = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd256_constant(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            WASM_SIMD_TEST_SIMD256_CONSTANT_VALUE_NUMBERING_TEST_TEST_BODY_VALUE.p() as *const u8,
        );
        let b = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd256_constant(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            WASM_SIMD_TEST_SIMD256_CONSTANT_VALUE_NUMBERING_TEST_TEST_BODY_VALUE.p() as *const u8,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::simd256_binop(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                a,
                b,
                Simd256BinopOpKind::S256Xor,
            )
            .base,
        );
    }
}

pub static WASM_SIMD_TEST_SIMD256_CONSTANT_VALUE_NUMBERING_TEST_TEST_BODY_VALUE: rt::Const<[u8; 32]> =
    rt::Const::new([
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30,
        31, 32,
    ]);

impl WasmSimdTestSimd256ConstantValueNumberingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmSimdTest::construct(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_SIMD_TEST_SIMD256_CONSTANT_VALUE_NUMBERING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmSimdTest::destroy(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd256ConstantValueNumberingTestVtable {
    pub destroy: unsafe fn(*mut WasmSimdTestSimd256ConstantValueNumberingTest),
    pub delete: unsafe fn(*mut WasmSimdTestSimd256ConstantValueNumberingTest),
    pub set_up: unsafe fn(*mut WasmSimdTestSimd256ConstantValueNumberingTest),
    pub tear_down: unsafe fn(*mut WasmSimdTestSimd256ConstantValueNumberingTest),
    pub test_body: unsafe fn(*mut WasmSimdTestSimd256ConstantValueNumberingTest),
    pub setup: unsafe fn(*mut WasmSimdTestSimd256ConstantValueNumberingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_SIMD_TEST_SIMD256_CONSTANT_VALUE_NUMBERING_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTestSimd256ConstantValueNumberingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTestSimd256ConstantValueNumberingTestVtable {
        destroy: WasmSimdTestSimd256ConstantValueNumberingTest::destroy,
        delete: |p0| unsafe {
            WasmSimdTestSimd256ConstantValueNumberingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: WasmSimdTestSimd256ConstantValueNumberingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for WasmSimdTestSimd256ConstantValueNumberingTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        WasmSimdTestSimd256ConstantValueNumberingTestTestBodyClosure::call(this, asm)
    }
}
