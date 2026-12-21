// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/wasm-simd-unittest.cc

use std::ptr;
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
use crate::lib::string::string;
use crate::src::common::globals::{SIMD128_SIZE, SIMD256_SIZE};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerGraphVisitor, AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor,
    AssemblerOpInterfaceGraphVisitorGraphVisitor,
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor, AssemblerOpInterfaceValueNumberingReducer,
    AssemblerOpInterfaceVariableReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::index::{ConstOrV, Simd128, V, Word32};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::{
    Opcode, OperationT, Simd128BinopOpKind, Simd128ConstantOp, Simd128ExtractLaneOpKind, Simd128ShuffleOpKind,
    Simd128SplatOpKind, Simd128UnaryOpKind, Simd256BinopOpKind,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::objects::objects::Object;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerDeadCodeEliminationReducer, AssemblerInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerMachineOptimizationReducer, AssemblerValueNumberingReducer,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_simd_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest {
    pub base: ReducerTest,
}

rt::derives!(WasmSimdTest, base: ReducerTest);

impl WasmSimdTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ReducerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_SIMD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ReducerTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestUpperToLowerF32x4AddReduceTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestUpperToLowerF32x4AddReduceTest, base: WasmSimdTest);

impl WasmSimdTestUpperToLowerF32x4AddReduceTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<WasmSimdTestUpperToLowerF32x4AddReduceTestTestBodyClosure>(
                1,
                Ptr::to(&mut WasmSimdTestUpperToLowerF32x4AddReduceTestTestBodyClosure { _empty: 0 })
            )
        );
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        test.run::<AssemblerDeadCodeEliminationReducer, DeadCodeEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >>();
        // We can only match pairwise fp operations.
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Simd128Reduce)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128Reduce)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            51
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"UpperToLowerF32x4AddReduce".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 26)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 26), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 26), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestUpperToLowerF32x4AddReduceTest>(TestFactoryImpl::<WasmSimdTestUpperToLowerF32x4AddReduceTest>::new_wasm_simd_test_upper_to_lower_f32x4_add_reduce_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestUpperToLowerF32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestUpperToLowerF32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let splat_kind = Simd128SplatOpKind::F32x4;
        let add_kind = Simd128BinopOpKind::F32x4Add;
        let extract_kind = Simd128ExtractLaneOpKind::F32x4;
        let shuffle_kind = Simd128ShuffleOpKind::I8x16;
        let input = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_splat(
            V::from_v_float32(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .float32_constant_f32(1.0f64 as f32),
            ),
            splat_kind,
        );
        let first_shuffle = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_shuffle(input, input, shuffle_kind, UPPER_TO_LOWER_1.p().cast());
        let first_add = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_binop(
            input,
            first_shuffle,
            add_kind,
        );
        let second_shuffle = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_shuffle(first_add, first_add, shuffle_kind, UPPER_TO_LOWER_2.p().cast());
        let second_add = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_binop(
            first_add,
            second_shuffle,
            add_kind,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .simd128_extract_lane(second_add, extract_kind, 0)
                .base,
        );
    }
}

pub static UPPER_TO_LOWER_1: rt::Const<[u8; 16]> =
    rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 0, 0, 0, 0, 0, 0, 0, 0]);

pub static UPPER_TO_LOWER_2: rt::Const<[u8; 16]> = rt::Const::new([4, 5, 6, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

impl WasmSimdTestUpperToLowerF32x4AddReduceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_UPPER_TO_LOWER_F32X4_ADD_REDUCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestUpperToLowerF32x4AddReduceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest, base: WasmSimdTest);

impl WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestTestBodyClosure>(
                1,
                Ptr::to(&mut WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestTestBodyClosure { _empty: 0 })
            )
        );
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        test.run::<AssemblerDeadCodeEliminationReducer, DeadCodeEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >>();
        // The first shuffle is not the one we're looking for.
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Simd128Reduce)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128Reduce)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            86
        );
    }
}

pub static WASM_SIMD_TEST_ALMOST_UPPER_TO_LOWER_I16X8_ADD_REDUCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_almost_upper_to_lower_i16x8_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_ALMOST_UPPER_TO_LOWER_I16X8_ADD_REDUCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"AlmostUpperToLowerI16x8AddReduce".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 54)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 54), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 54), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestAlmostUpperToLowerI16x8AddReduceTest>(TestFactoryImpl::<WasmSimdTestAlmostUpperToLowerI16x8AddReduceTest>::new_wasm_simd_test_almost_upper_to_lower_i16x8_add_reduce_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let splat_kind = Simd128SplatOpKind::I16x8;
        let add_kind = Simd128BinopOpKind::I16x8Add;
        let extract_kind = Simd128ExtractLaneOpKind::I16x8U;
        let shuffle_kind = Simd128ShuffleOpKind::I8x16;
        let input = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_splat(V::from_v_object(asm.get_parameter::<Object>(0)), splat_kind);
        let first_shuffle = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_shuffle(input, input, shuffle_kind, ALMOST_UPPER_TO_LOWER_1.p().cast());
        let first_add = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_binop(
            input,
            first_shuffle,
            add_kind,
        );
        let second_shuffle = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_shuffle(first_add, first_add, shuffle_kind, TEST_BODY_UPPER_TO_LOWER_2.p().cast());
        let second_add = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_binop(
            first_add,
            second_shuffle,
            add_kind,
        );
        let third_shuffle = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_shuffle(second_add, second_add, shuffle_kind, UPPER_TO_LOWER_3.p().cast());
        let third_add = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_binop(
            second_add,
            third_shuffle,
            add_kind,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .simd128_extract_lane(third_add, extract_kind, 0)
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
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_ALMOST_UPPER_TO_LOWER_I16X8_ADD_REDUCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestAlmostUpperToLowerI16x8AddReduceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestUpperToLowerI32x4AddReduceTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestUpperToLowerI32x4AddReduceTest, base: WasmSimdTest);

impl WasmSimdTestUpperToLowerI32x4AddReduceTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<WasmSimdTestUpperToLowerI32x4AddReduceTestTestBodyClosure>(
                1,
                Ptr::to(&mut WasmSimdTestUpperToLowerI32x4AddReduceTestTestBodyClosure { _empty: 0 })
            )
        );
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        test.run::<AssemblerDeadCodeEliminationReducer, DeadCodeEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >>();
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Simd128Reduce)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128Reduce)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            119
        );
    }
}

pub static WASM_SIMD_TEST_UPPER_TO_LOWER_I32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_upper_to_lower_i32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_UPPER_TO_LOWER_I32X4_ADD_REDUCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"UpperToLowerI32x4AddReduce".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 89)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 89), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 89), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestUpperToLowerI32x4AddReduceTest>(TestFactoryImpl::<WasmSimdTestUpperToLowerI32x4AddReduceTest>::new_wasm_simd_test_upper_to_lower_i32x4_add_reduce_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestUpperToLowerI32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestUpperToLowerI32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let splat_kind = Simd128SplatOpKind::I32x4;
        let add_kind = Simd128BinopOpKind::I32x4Add;
        let extract_kind = Simd128ExtractLaneOpKind::I32x4;
        let shuffle_kind = Simd128ShuffleOpKind::I8x16;
        let input = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_splat(V::from_v_object(asm.get_parameter::<Object>(0)), splat_kind);
        let first_shuffle = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_shuffle(input, input, shuffle_kind, TEST_BODY_UPPER_TO_LOWER_1.p().cast());
        let first_add = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_binop(
            input,
            first_shuffle,
            add_kind,
        );
        let second_shuffle = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_shuffle(
                first_add,
                first_add,
                shuffle_kind,
                WASM_SIMD_TEST_UPPER_TO_LOWER_I32X4_ADD_REDUCE_TEST_TEST_BODY_UPPER_TO_LOWER_2.p().cast(),
            );
        let second_add = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_binop(
            first_add,
            second_shuffle,
            add_kind,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .simd128_extract_lane(second_add, extract_kind, 0)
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
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_UPPER_TO_LOWER_I32X4_ADD_REDUCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestUpperToLowerI32x4AddReduceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestPairwiseF32x4AddReduceTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestPairwiseF32x4AddReduceTest, base: WasmSimdTest);

impl WasmSimdTestPairwiseF32x4AddReduceTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<WasmSimdTestPairwiseF32x4AddReduceTestTestBodyClosure>(
                1,
                Ptr::to(&mut WasmSimdTestPairwiseF32x4AddReduceTestTestBodyClosure { _empty: 0 })
            )
        );
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        test.run::<AssemblerDeadCodeEliminationReducer, DeadCodeEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >>();
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Simd128Reduce)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128Reduce)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            153
        );
    }
}

pub static WASM_SIMD_TEST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_pairwise_f32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"PairwiseF32x4AddReduce".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 123)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 123), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 123), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestPairwiseF32x4AddReduceTest>(TestFactoryImpl::<WasmSimdTestPairwiseF32x4AddReduceTest>::new_wasm_simd_test_pairwise_f32x4_add_reduce_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestPairwiseF32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestPairwiseF32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let splat_kind = Simd128SplatOpKind::F32x4;
        let add_kind = Simd128BinopOpKind::F32x4Add;
        let extract_kind = Simd128ExtractLaneOpKind::F32x4;
        let shuffle_kind = Simd128ShuffleOpKind::I8x16;
        let input = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_splat(
            V::from_v_float32(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .float32_constant_f32(1.0f64 as f32),
            ),
            splat_kind,
        );
        let first_shuffle = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_shuffle(
                input,
                input,
                shuffle_kind,
                WASM_SIMD_TEST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_BODY_UPPER_TO_LOWER_1.p().cast(),
            );
        let first_add = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_binop(
            input,
            first_shuffle,
            add_kind,
        );
        let second_shuffle = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_shuffle(
                first_add,
                first_add,
                shuffle_kind,
                WASM_SIMD_TEST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_BODY_UPPER_TO_LOWER_2.p().cast(),
            );
        let second_add = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_binop(
            first_add,
            second_shuffle,
            add_kind,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .simd128_extract_lane(second_add, extract_kind, 0)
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
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_PAIRWISE_F32X4_ADD_REDUCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestPairwiseF32x4AddReduceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestAlmostPairwiseF32x4AddReduceTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestAlmostPairwiseF32x4AddReduceTest, base: WasmSimdTest);

impl WasmSimdTestAlmostPairwiseF32x4AddReduceTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<WasmSimdTestAlmostPairwiseF32x4AddReduceTestTestBodyClosure>(
                1,
                Ptr::to(&mut WasmSimdTestAlmostPairwiseF32x4AddReduceTestTestBodyClosure { _empty: 0 })
            )
        );
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        test.run::<AssemblerDeadCodeEliminationReducer, DeadCodeEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >>();
        // There's an additional addition.
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Simd128Reduce)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128Reduce)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            185
        );
    }
}

pub static WASM_SIMD_TEST_ALMOST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_almost_pairwise_f32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_ALMOST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"AlmostPairwiseF32x4AddReduce".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 157)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 157), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 157), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestAlmostPairwiseF32x4AddReduceTest>(TestFactoryImpl::<WasmSimdTestAlmostPairwiseF32x4AddReduceTest>::new_wasm_simd_test_almost_pairwise_f32x4_add_reduce_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestAlmostPairwiseF32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestAlmostPairwiseF32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let splat_kind = Simd128SplatOpKind::F32x4;
        let add_kind = Simd128BinopOpKind::F32x4Add;
        let extract_kind = Simd128ExtractLaneOpKind::F32x4;
        let shuffle_kind = Simd128ShuffleOpKind::I8x16;
        let input = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_splat(
            V::from_v_float32(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .float32_constant_f32(1.0f64 as f32),
            ),
            splat_kind,
        );
        let first_shuffle = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_shuffle(
                input,
                input,
                shuffle_kind,
                WASM_SIMD_TEST_ALMOST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_BODY_UPPER_TO_LOWER_1.p().cast(),
            );
        let first_add = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_binop(
            input,
            first_shuffle,
            add_kind,
        );
        let second_shuffle = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_shuffle(
                first_add,
                first_add,
                shuffle_kind,
                WASM_SIMD_TEST_ALMOST_PAIRWISE_F32X4_ADD_REDUCE_TEST_TEST_BODY_UPPER_TO_LOWER_2.p().cast(),
            );
        let tricksy_add = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_binop(first_add, first_add, add_kind);
        let second_add = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_binop(
            tricksy_add,
            second_shuffle,
            add_kind,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .simd128_extract_lane(second_add, extract_kind, 0)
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
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_ALMOST_PAIRWISE_F32X4_ADD_REDUCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestAlmostPairwiseF32x4AddReduceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSingleExtMulI8DotTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestSingleExtMulI8DotTest, base: WasmSimdTest);

impl WasmSimdTestSingleExtMulI8DotTest {
    pub unsafe fn test_body(&self) {
        let converts = array::<Simd128UnaryOpKind, 4> {
            __elems: [
                Simd128UnaryOpKind::I16x8SConvertI8x16Low,
                Simd128UnaryOpKind::I16x8SConvertI8x16High,
                Simd128UnaryOpKind::I16x8UConvertI8x16Low,
                Simd128UnaryOpKind::I16x8UConvertI8x16High,
            ],
        };
        for mut unop_kind in rt::values(converts.begin_mut().__i, converts.end_mut().__i) {
            rt::object!(
                TestInstance,
                test = self.create_from_graph::<WasmSimdTestSingleExtMulI8DotTestTestBodyClosure>(
                    1,
                    Ptr::to(&mut WasmSimdTestSingleExtMulI8DotTestTestBodyClosure { unop_kind: unop_kind.p() })
                )
            );
            test.run::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor, InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>>>();
            test.run::<AssemblerDeadCodeEliminationReducer, DeadCodeEliminationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
            >>();
            assert_eq!(
                Ptr::to(&mut test.count_op(Opcode::Simd128Unary)),
                Ptr::to(&mut 2),
                usize,
                u32,
                c"test.CountOp(Opcode::kSimd128Unary)",
                c"2u",
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
                213
            );
            assert_eq_2!(
                Ptr::to(&mut test.count_op(Opcode::Simd128Binop)),
                Ptr::to(&mut 1),
                usize,
                u32,
                c"test.CountOp(Opcode::kSimd128Binop)",
                c"1u",
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
                214
            );
        }
    }
}

pub static WASM_SIMD_TEST_SINGLE_EXT_MUL_I8_DOT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_single_ext_mul_i8_dot_test_test_info() {
    *WASM_SIMD_TEST_SINGLE_EXT_MUL_I8_DOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SingleExtMulI8Dot".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    188,
                ))
                .0,
            ),
            get_type_id_wasm_simd_test(),
            SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(),
                188,
            ),
            SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(),
                188,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestSingleExtMulI8DotTest>(
                    TestFactoryImpl::<WasmSimdTestSingleExtMulI8DotTest>::new_wasm_simd_test_single_ext_mul_i8_dot_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSingleExtMulI8DotTestTestBodyClosure {
    pub unop_kind: Ptr<Simd128UnaryOpKind>,
}

impl WasmSimdTestSingleExtMulI8DotTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let splat_kind = Simd128SplatOpKind::I8x16;
        let input = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_splat(
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(16),
            ),
            splat_kind,
        );
        let left = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_unary(input, *self.unop_kind);
        let right = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_unary(input, *self.unop_kind);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .simd128_binop(left, right, Simd128BinopOpKind::I32x4DotI16x8S)
                .base,
        );
    }
}

impl WasmSimdTestSingleExtMulI8DotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_SIMD_TEST_SINGLE_EXT_MUL_I8_DOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestSingleExtMulI8DotTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestAddPairwiseMulI8DotTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestAddPairwiseMulI8DotTest, base: WasmSimdTest);

impl WasmSimdTestAddPairwiseMulI8DotTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<WasmSimdTestAddPairwiseMulI8DotTestTestBodyClosure>(
                1,
                Ptr::to(&mut WasmSimdTestAddPairwiseMulI8DotTestTestBodyClosure { _empty: 0 })
            )
        );
        test.run::<AssemblerInstructionSelectionNormalizationReducerGraphVisitor, InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>>>();
        test.run::<AssemblerDeadCodeEliminationReducer, DeadCodeEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >>();
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Simd128Unary)),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128Unary)",
            c"2u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            238
        );
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Simd128Binop)),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128Binop)",
            c"1u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            239
        );
    }
}

pub static WASM_SIMD_TEST_ADD_PAIRWISE_MUL_I8_DOT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_add_pairwise_mul_i8_dot_test_test_info() {
    *WASM_SIMD_TEST_ADD_PAIRWISE_MUL_I8_DOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddPairwiseMulI8Dot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 219)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 219), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 219), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestAddPairwiseMulI8DotTest>(TestFactoryImpl::<WasmSimdTestAddPairwiseMulI8DotTest>::new_wasm_simd_test_add_pairwise_mul_i8_dot_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestAddPairwiseMulI8DotTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestAddPairwiseMulI8DotTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let splat_kind = Simd128SplatOpKind::I8x16;
        let input = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_splat(
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(16),
            ),
            splat_kind,
        );
        let left = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_unary(input, Simd128UnaryOpKind::I16x8SConvertI8x16Low);
        let right = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_unary(input, Simd128UnaryOpKind::I16x8UConvertI8x16High);
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .simd128_binop(left, right, Simd128BinopOpKind::I32x4DotI16x8S)
                .base,
        );
    }
}

impl WasmSimdTestAddPairwiseMulI8DotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_ADD_PAIRWISE_MUL_I8_DOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestAddPairwiseMulI8DotTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd256Extract128LaneConstantFoldingTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestSimd256Extract128LaneConstantFoldingTest, base: WasmSimdTest);

impl WasmSimdTestSimd256Extract128LaneConstantFoldingTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<WasmSimdTestSimd256Extract128LaneConstantFoldingTestTestBodyClosure>(
                0,
                Ptr::to(&mut WasmSimdTestSimd256Extract128LaneConstantFoldingTestTestBodyClosure { _empty: 0 })
            )
        );
        // Running MachineOptimizationReduce to optimize the Extract.
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        // Running an empty phase to remove the unused operations.
        test.run::<AssemblerGraphVisitor, EmitProjectionReducer<AssemblerOpInterfaceGraphVisitorGraphVisitor>>();
        // The simd256_constant and the Extract should have been eliminated.
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Simd256Constant)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd256Constant)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            324
        );
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Simd256Extract128Lane)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd256Extract128Lane)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            325
        );
        // Testing that `low` and `high` have the right value.
        let actual_low = test
            .get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"low".p(), rt::zeroed!(allocator<i8>))).0))
            .get_as::<Simd128ConstantOp, { OperationT::<Simd128ConstantOp>::OPCODE as u8 }>()
            .value
            .data();
        let actual_high = test
            .get_capture(Ptr::to(&mut rt::scoped(string::with_value(c"high".p(), rt::zeroed!(allocator<i8>))).0))
            .get_as::<Simd128ConstantOp, { OperationT::<Simd128ConstantOp>::OPCODE as u8 }>()
            .value
            .data();
        for i in 0..SIMD128_SIZE {
            assert_eq!(
                EXPECTED_LOW.p().cast::<u8>().offset(i as isize),
                actual_low.offset(i as isize),
                u8,
                u8,
                c"expected_low[i]",
                c"actual_low[i]",
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
                339
            );
            assert_eq_2!(
                EXPECTED_HIGH.p().cast::<u8>().offset(i as isize),
                actual_high.offset(i as isize),
                u8,
                u8,
                c"expected_high[i]",
                c"actual_high[i]",
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
                340
            );
        }
    }
}

pub static WASM_SIMD_TEST_SIMD256_EXTRACT128_LANE_CONSTANT_FOLDING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_simd256_extract128_lane_constant_folding_test_test_info() {
    *WASM_SIMD_TEST_SIMD256_EXTRACT128_LANE_CONSTANT_FOLDING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"Simd256Extract128Lane_ConstantFolding".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 300)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 300), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 300), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestSimd256Extract128LaneConstantFoldingTest>(TestFactoryImpl::<WasmSimdTestSimd256Extract128LaneConstantFoldingTest>::new_wasm_simd_test_simd256_extract128_lane_constant_folding_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd256Extract128LaneConstantFoldingTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestSimd256Extract128LaneConstantFoldingTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let simd256_cst = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd256_constant(TEST_BODY_CST.p().cast());
        let low = V::<Simd128>::from_op_index(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .simd256_extract128_lane(simd256_cst, 0),
        );
        // DCHECK(__ output_graph().Get(low).template Is<Simd256Extract128LaneOp>());
        asm.capture_v(low, Ptr::to(&mut rt::scoped(string::with_value(c"low".p(), rt::zeroed!(allocator<i8>))).0));
        let high = V::<Simd128>::from_op_index(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .simd256_extract128_lane(simd256_cst, 1),
        );
        // DCHECK(__ output_graph().Get(high).template Is<Simd256Extract128LaneOp>());
        asm.capture_v(high, Ptr::to(&mut rt::scoped(string::with_value(c"high".p(), rt::zeroed!(allocator<i8>))).0));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .simd128_binop(high, low, Simd128BinopOpKind::F16x8Add)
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
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_SIMD256_EXTRACT128_LANE_CONSTANT_FOLDING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestSimd256Extract128LaneConstantFoldingTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest, base: WasmSimdTest);

impl WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_with_is_wasm::<WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestTestBodyClosure>(1, Ptr::to(&mut WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestTestBodyClosure { _empty: 0 }), true));
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        test.run::<AssemblerDeadCodeEliminationReducer, DeadCodeEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >>();
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Simd128ExtractLane)),
            Ptr::to(&mut 4),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128ExtractLane)",
            c"4u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            377
        );
    }
}

pub static WASM_SIMD_TEST_OPTIMIZATION_CASE_ASYMMETRICAL_I32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_optimization_case_asymmetrical_i32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_OPTIMIZATION_CASE_ASYMMETRICAL_I32X4_ADD_REDUCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"OptimizationCaseAsymmetricalI32x4AddReduce".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 346)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 346), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 346), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest>(TestFactoryImpl::<WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest>::new_wasm_simd_test_optimization_case_asymmetrical_i32x4_add_reduce_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let splat_kind = Simd128SplatOpKind::I32x4;
        let extract_kind = Simd128ExtractLaneOpKind::I32x4;
        // Testing graph like (i.3 ADD (i.2 ADD (i.1 ADD i.0)))
        let input = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_splat(
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(9),
            ),
            splat_kind,
        );
        let extract1 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                0,
            ),
        );
        let extract2 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                1,
            ),
        );
        let extract3 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                2,
            ),
        );
        let extract4 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                3,
            ),
        );
        let add1 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(extract1), ConstOrV::from_v(extract2));
        let add2 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(add1), ConstOrV::from_v(extract3));
        let add3 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(add2), ConstOrV::from_v(extract4));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(add3.base);
    }
}

impl WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_OPTIMIZATION_CASE_ASYMMETRICAL_I32X4_ADD_REDUCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestOptimizationCaseAsymmetricalI32x4AddReduceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest, base: WasmSimdTest);

impl WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_with_is_wasm::<WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestTestBodyClosure>(1, Ptr::to(&mut WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestTestBodyClosure { _empty: 0 }), true));
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        test.run::<AssemblerDeadCodeEliminationReducer, DeadCodeEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >>();
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Simd128ExtractLane)),
            Ptr::to(&mut 4),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128ExtractLane)",
            c"4u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            412
        );
    }
}

pub static WASM_SIMD_TEST_OPTIMIZATION_CASE_SYMMETRICAL_I32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_optimization_case_symmetrical_i32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_OPTIMIZATION_CASE_SYMMETRICAL_I32X4_ADD_REDUCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"OptimizationCaseSymmetricalI32x4AddReduce".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 381)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 381), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 381), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest>(TestFactoryImpl::<WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest>::new_wasm_simd_test_optimization_case_symmetrical_i32x4_add_reduce_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let splat_kind = Simd128SplatOpKind::I32x4;
        let extract_kind = Simd128ExtractLaneOpKind::I32x4;
        // Testing graph like ((i.3 ADD i.2) ADD (i.1 ADD i.0)))
        let input = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_splat(
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(9),
            ),
            splat_kind,
        );
        let extract1 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                0,
            ),
        );
        let extract2 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                1,
            ),
        );
        let extract3 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                2,
            ),
        );
        let extract4 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                3,
            ),
        );
        let add1 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(extract1), ConstOrV::from_v(extract2));
        let add2 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(extract3), ConstOrV::from_v(extract4));
        let add3 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(add1), ConstOrV::from_v(add2));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(add3.base);
    }
}

impl WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_OPTIMIZATION_CASE_SYMMETRICAL_I32X4_ADD_REDUCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestOptimizationCaseSymmetricalI32x4AddReduceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest, base: WasmSimdTest);

impl WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_with_is_wasm::<WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestTestBodyClosure>(1, Ptr::to(&mut WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestTestBodyClosure { _empty: 0 }), true));
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        test.run::<AssemblerDeadCodeEliminationReducer, DeadCodeEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >>();
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Simd128Reduce)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128Reduce)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            447
        );
    }
}

pub static WASM_SIMD_TEST_FAILURE_CASE_DUPLICATE_INPUTS_I32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_failure_case_duplicate_inputs_i32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_FAILURE_CASE_DUPLICATE_INPUTS_I32X4_ADD_REDUCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"FailureCaseDuplicateInputsI32x4AddReduce".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 416)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 416), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 416), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest>(TestFactoryImpl::<WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest>::new_wasm_simd_test_failure_case_duplicate_inputs_i32x4_add_reduce_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let splat_kind = Simd128SplatOpKind::I32x4;
        let extract_kind = Simd128ExtractLaneOpKind::I32x4;
        // Testing graph like (i.0 ADD (i.0 ADD (i.0 ADD i.0)))
        let input = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_splat(
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(9),
            ),
            splat_kind,
        );
        let extract1 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                0,
            ),
        );
        let extract2 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                0,
            ),
        );
        let extract3 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                0,
            ),
        );
        let extract4 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                0,
            ),
        );
        let add1 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(extract1), ConstOrV::from_v(extract2));
        let add2 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(add1), ConstOrV::from_v(extract3));
        let add3 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(add2), ConstOrV::from_v(extract4));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(add3.base);
    }
}

impl WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_FAILURE_CASE_DUPLICATE_INPUTS_I32X4_ADD_REDUCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestFailureCaseDuplicateInputsI32x4AddReduceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest, base: WasmSimdTest);

impl WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest {
    pub unsafe fn test_body(&self) {
        rt::object!(TestInstance, test = self.create_from_graph_with_is_wasm::<WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestTestBodyClosure>(1, Ptr::to(&mut WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestTestBodyClosure { _empty: 0 }), true));
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        test.run::<AssemblerDeadCodeEliminationReducer, DeadCodeEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >>();
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Simd128Reduce)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128Reduce)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            483
        );
    }
}

pub static WASM_SIMD_TEST_FAILURE_CASE_DUPLICATE_INPUTS2_I32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_failure_case_duplicate_inputs2_i32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_FAILURE_CASE_DUPLICATE_INPUTS2_I32X4_ADD_REDUCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"FailureCaseDuplicateInputs2I32x4AddReduce".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 451)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 451), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 451), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest>(TestFactoryImpl::<WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest>::new_wasm_simd_test_failure_case_duplicate_inputs2_i32x4_add_reduce_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let splat_kind = Simd128SplatOpKind::I32x4;
        let extract_kind = Simd128ExtractLaneOpKind::I32x4;
        let input = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_splat(
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(9),
            ),
            splat_kind,
        );
        let extract1 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                0,
            ),
        );
        let extract2 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                1,
            ),
        );
        let extract3 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                2,
            ),
        );
        let extract4 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input,
                extract_kind,
                3,
            ),
        );
        let add1 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(extract3), ConstOrV::from_v(extract4));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(extract3), ConstOrV::from_v(extract3));
        let add2 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(extract2), ConstOrV::from_v(extract1));
        let add3 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(extract2), ConstOrV::from_v(add1));
        let add4 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(add2), ConstOrV::from_v(add3));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(add4.base);
    }
}

impl WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_FAILURE_CASE_DUPLICATE_INPUTS2_I32X4_ADD_REDUCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestFailureCaseDuplicateInputs2I32x4AddReduceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest, base: WasmSimdTest);

impl WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self
                .create_from_graph_with_is_wasm::<WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestTestBodyClosure>(
                    1,
                    Ptr::to(&mut WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestTestBodyClosure { _empty: 0 }),
                    true
                )
        );
        test.run::<AssemblerMachineOptimizationReducer, MachineOptimizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
        >>();
        test.run::<AssemblerDeadCodeEliminationReducer, DeadCodeEliminationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>,
        >>();
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Simd128Reduce)),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128Reduce)",
            c"0u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            519
        );
    }
}

pub static WASM_SIMD_TEST_FAILURE_CASE_MIXED_INPUTS_I32X4_ADD_REDUCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_failure_case_mixed_inputs_i32x4_add_reduce_test_test_info() {
    *WASM_SIMD_TEST_FAILURE_CASE_MIXED_INPUTS_I32X4_ADD_REDUCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"FailureCaseMixedInputsI32x4AddReduce".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 487)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 487), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 487), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest>(TestFactoryImpl::<WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest>::new_wasm_simd_test_failure_case_mixed_inputs_i32x4_add_reduce_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let splat_kind = Simd128SplatOpKind::I32x4;
        let extract_kind = Simd128ExtractLaneOpKind::I32x4;
        // Testing graph like (i.3 ADD (i.2 ADD (j.1 ADD j.0)))
        let input1 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_splat(
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(9),
            ),
            splat_kind,
        );
        let input2 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_splat(
            V::from_v_word32_word_with_bits(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).word32_constant_i32(9),
            ),
            splat_kind,
        );
        let extract1 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input1,
                extract_kind,
                0,
            ),
        );
        let extract2 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input1,
                extract_kind,
                1,
            ),
        );
        let extract3 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input2,
                extract_kind,
                2,
            ),
        );
        let extract4 = V::<Word32>::cast(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_extract_lane(
                input2,
                extract_kind,
                3,
            ),
        );
        let add1 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(extract1), ConstOrV::from_v(extract2));
        let add2 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(add1), ConstOrV::from_v(extract3));
        let add3 = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .word32_add(ConstOrV::from_v(add2), ConstOrV::from_v(extract4));
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(add3.base);
    }
}

impl WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_FAILURE_CASE_MIXED_INPUTS_I32X4_ADD_REDUCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestFailureCaseMixedInputsI32x4AddReduceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

// GVN has to see through the member arrays of {Simd128ConstantOp},
// {Simd128ShuffleOp} and {Simd256ConstantOp}.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd128ConstantValueNumberingTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestSimd128ConstantValueNumberingTest, base: WasmSimdTest);

impl WasmSimdTestSimd128ConstantValueNumberingTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<WasmSimdTestSimd128ConstantValueNumberingTestTestBodyClosure>(
                1,
                Ptr::to(&mut WasmSimdTestSimd128ConstantValueNumberingTestTestBodyClosure { _empty: 0 })
            )
        );
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Simd128Constant)),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128Constant)",
            c"2u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            535
        );
        test.run::<AssemblerValueNumberingReducer, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>>();
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Simd128Constant)),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128Constant)",
            c"1u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            537
        );
    }
}

pub static WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_simd128_constant_value_numbering_test_test_info() {
    *WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"Simd128ConstantValueNumbering".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 526)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 526), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 526), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestSimd128ConstantValueNumberingTest>(TestFactoryImpl::<WasmSimdTestSimd128ConstantValueNumberingTest>::new_wasm_simd_test_simd128_constant_value_numbering_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd128ConstantValueNumberingTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestSimd128ConstantValueNumberingTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_constant(TEST_BODY_VALUE.p().cast());
        let b = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_constant(TEST_BODY_VALUE.p().cast());
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .simd128_binop(a, b, Simd128BinopOpKind::S128Xor)
                .base,
        );
    }
}

pub static TEST_BODY_VALUE: rt::Const<[u8; 16]> =
    rt::Const::new([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);

impl WasmSimdTestSimd128ConstantValueNumberingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_TEST_VTABLE));
        // GVN has to see through the member arrays of {Simd128ConstantOp},
        // {Simd128ShuffleOp} and {Simd256ConstantOp}.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestSimd128ConstantValueNumberingTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Counterpart to the test above: distinct constants must not collapse.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest, base: WasmSimdTest);

impl WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self
                .create_from_graph::<WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestTestBodyClosure>(
                    1,
                    Ptr::to(&mut WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestTestBodyClosure {
                        _empty: 0
                    })
                )
        );
        test.run::<AssemblerValueNumberingReducer, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>>();
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Simd128Constant)),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128Constant)",
            c"2u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            554
        );
    }
}

pub static WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_DISTINCT_VALUES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_simd128_constant_value_numbering_distinct_values_test_test_info() {
    *WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_DISTINCT_VALUES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"Simd128ConstantValueNumberingDistinctValues".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 541)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 541), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 541), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest>(TestFactoryImpl::<WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTest>::new_wasm_simd_test_simd128_constant_value_numbering_distinct_values_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        // Differs from {kValue} in the last byte only.
        let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_constant(
            WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_DISTINCT_VALUES_TEST_TEST_BODY_VALUE.p().cast(),
        );
        let b = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd128_constant(TEST_BODY_OTHER.p().cast());
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .simd128_binop(a, b, Simd128BinopOpKind::S128Xor)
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
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_SIMD128_CONSTANT_VALUE_NUMBERING_DISTINCT_VALUES_TEST_VTABLE));
        // Counterpart to the test above: distinct constants must not collapse.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestSimd128ConstantValueNumberingDistinctValuesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd128ShuffleValueNumberingTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestSimd128ShuffleValueNumberingTest, base: WasmSimdTest);

impl WasmSimdTestSimd128ShuffleValueNumberingTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<WasmSimdTestSimd128ShuffleValueNumberingTestTestBodyClosure>(
                1,
                Ptr::to(&mut WasmSimdTestSimd128ShuffleValueNumberingTestTestBodyClosure { _empty: 0 })
            )
        );
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Simd128Shuffle)),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128Shuffle)",
            c"3u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            574
        );
        test.run::<AssemblerValueNumberingReducer, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>>();
        // {a} and {b} collapse; {c} has a different shuffle and stays.
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Simd128Shuffle)),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd128Shuffle)",
            c"2u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            577
        );
    }
}

pub static WASM_SIMD_TEST_SIMD128_SHUFFLE_VALUE_NUMBERING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_simd128_shuffle_value_numbering_test_test_info() {
    *WASM_SIMD_TEST_SIMD128_SHUFFLE_VALUE_NUMBERING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"Simd128ShuffleValueNumbering".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 557)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 557), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 557), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestSimd128ShuffleValueNumberingTest>(TestFactoryImpl::<WasmSimdTestSimd128ShuffleValueNumberingTest>::new_wasm_simd_test_simd128_shuffle_value_numbering_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd128ShuffleValueNumberingTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestSimd128ShuffleValueNumberingTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        // Differs in the first byte, which selects from the second operand.
        let shuffle_kind = Simd128ShuffleOpKind::I8x16;
        let input = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_splat(
            V::from_v_float32(
                rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                    .float32_constant_f32(1.0f64 as f32),
            ),
            Simd128SplatOpKind::F32x4,
        );
        let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_shuffle(
            input,
            input,
            shuffle_kind,
            TEST_BODY_SHUFFLE.p().cast(),
        );
        let b = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_shuffle(
            input,
            input,
            shuffle_kind,
            TEST_BODY_SHUFFLE.p().cast(),
        );
        let c = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_shuffle(
            input,
            input,
            shuffle_kind,
            WASM_SIMD_TEST_SIMD128_SHUFFLE_VALUE_NUMBERING_TEST_TEST_BODY_OTHER.p().cast(),
        );
        let ab = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).simd128_binop(
            a,
            b,
            Simd128BinopOpKind::S128Xor,
        );
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .simd128_binop(ab, c, Simd128BinopOpKind::S128Xor)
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
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_SIMD128_SHUFFLE_VALUE_NUMBERING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestSimd128ShuffleValueNumberingTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd256ConstantValueNumberingTest {
    pub base: WasmSimdTest,
}

rt::derives!(WasmSimdTestSimd256ConstantValueNumberingTest, base: WasmSimdTest);

impl WasmSimdTestSimd256ConstantValueNumberingTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            TestInstance,
            test = self.create_from_graph::<WasmSimdTestSimd256ConstantValueNumberingTestTestBodyClosure>(
                1,
                Ptr::to(&mut WasmSimdTestSimd256ConstantValueNumberingTestTestBodyClosure { _empty: 0 })
            )
        );
        assert_eq!(
            Ptr::to(&mut test.count_op(Opcode::Simd256Constant)),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd256Constant)",
            c"2u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            591
        );
        test.run::<AssemblerValueNumberingReducer, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>>();
        assert_eq_2!(
            Ptr::to(&mut test.count_op(Opcode::Simd256Constant)),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"test.CountOp(Opcode::kSimd256Constant)",
            c"1u",
            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc",
            593
        );
    }
}

pub static WASM_SIMD_TEST_SIMD256_CONSTANT_VALUE_NUMBERING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_simd_test_simd256_constant_value_numbering_test_test_info() {
    *WASM_SIMD_TEST_SIMD256_CONSTANT_VALUE_NUMBERING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmSimdTest".p(), rt::zeroed!(allocator<i8>))).0), c"Simd256ConstantValueNumbering".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 581)).0), get_type_id_wasm_simd_test(), SuiteApiResolver::<WasmSimdTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 581), SuiteApiResolver::<WasmSimdTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".p(), 581), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmSimdTestSimd256ConstantValueNumberingTest>(TestFactoryImpl::<WasmSimdTestSimd256ConstantValueNumberingTest>::new_wasm_simd_test_simd256_constant_value_numbering_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTestSimd256ConstantValueNumberingTestTestBodyClosure {
    pub _empty: u8,
}

impl WasmSimdTestSimd256ConstantValueNumberingTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, asm: Ptr<TestInstance>) {
        let a = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd256_constant(WASM_SIMD_TEST_SIMD256_CONSTANT_VALUE_NUMBERING_TEST_TEST_BODY_VALUE.p().cast());
        let b = rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
            .simd256_constant(WASM_SIMD_TEST_SIMD256_CONSTANT_VALUE_NUMBERING_TEST_TEST_BODY_VALUE.p().cast());
        rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer).return_(
            rt::base_after!(asm.call(), AssemblerData, AssemblerOpInterfaceVariableReducer)
                .simd256_binop(a, b, Simd256BinopOpKind::S256Xor)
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
    pub unsafe fn construct(&self) {
        WasmSimdTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_SIMD_TEST_SIMD256_CONSTANT_VALUE_NUMBERING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmSimdTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmSimdTestSimd256ConstantValueNumberingTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ReducerTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
