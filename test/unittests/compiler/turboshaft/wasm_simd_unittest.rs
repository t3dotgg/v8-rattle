// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/wasm-simd-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_0956_00956, __Cr_unique_ptr_4138_54138, __Cr_unique_ptr_9318_e9318, __Cr_unique_ptr_c29a_3c29a,
    make_unique_T_712, unique_ptr_2753, unique_ptr_330e, unique_ptr_3640, unique_ptr_3bd3, unique_ptr_64cf,
    unique_ptr_68cd, unique_ptr_864d, unique_ptr_8f66, unique_ptr_a216, unique_ptr_af87, unique_ptr_c2b8,
    unique_ptr_e57b, unique_ptr_fe85,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::basic_string;
use crate::src::common::globals::{kSimd128Size, kSimd256Size};
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitter_c6a5, ReducerBase};
use crate::src::compiler::turboshaft::index::{Any, ConstOrV_Word32_u32, FloatWithBits, V, WordWithBits};
use crate::src::compiler::turboshaft::operations::{
    OperationT, Simd128ConstantOp, Simd128UnaryOp_Kind, opcode, simd128_binop_op_kind, simd128_extract_lane_op_kind,
    simd128_shuffle_op_kind, simd128_splat_op_kind, simd128_unary_op_kind, simd256_binop_op_kind,
};
use crate::src::flags::flags::FlagValues;
use crate::src::objects::objects::Object;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{
    ReducerTest, TestInstance, TestInstance_CapturedOperation,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmSimdTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest),
    pub delete: unsafe fn(*mut WasmSimdTest),
    pub SetUp: unsafe fn(*mut WasmSimdTest),
    pub TearDown: unsafe fn(*mut WasmSimdTest),
    pub TestBody: unsafe fn(*mut WasmSimdTest),
    pub Setup: unsafe fn(*mut WasmSimdTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_VTABLE: rt::Const<(rt::VTable<WasmSimdTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_vtable {
        destroy: WasmSimdTest::dtor,
        delete: |p0| unsafe {
            WasmSimdTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) = &raw const WasmSimdTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_UpperToLowerF32x4AddReduce_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_UpperToLowerF32x4AddReduce_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_UpperToLowerF32x4AddReduce_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_UpperToLowerF32x4AddReduce_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_UpperToLowerF32x4AddReduce_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_UpperToLowerF32x4AddReduce_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_UpperToLowerF32x4AddReduce_Test),
    pub Setup: unsafe fn(*mut WasmSimdTest_UpperToLowerF32x4AddReduce_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_UpperToLowerF32x4AddReduce_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_UpperToLowerF32x4AddReduce_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_UpperToLowerF32x4AddReduce_Test_vtable {
        destroy: WasmSimdTest_UpperToLowerF32x4AddReduce_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_UpperToLowerF32x4AddReduce_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_UpperToLowerF32x4AddReduce_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_UpperToLowerF32x4AddReduce_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_fd228(
            test,
            this as *mut ReducerTest,
            1,
            &WasmSimdTest_UpperToLowerF32x4AddReduce_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        TestInstance::Run_DeadCodeEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // We can only match pairwise fp operations.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_UpperToLowerF32x4AddReduce_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSimdTest_UpperToLowerF32x4AddReduce_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_UpperToLowerF32x4AddReduce_Test_test_info_() {
    *WasmSimdTest_UpperToLowerF32x4AddReduce_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e57b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UpperToLowerF32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                26,
            ),
            unique_ptr_e57b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSimdTest_UpperToLowerF32x4AddReduce_Test>>(
                    TestFactoryImpl::<WasmSimdTest_UpperToLowerF32x4AddReduce_Test>::internal_new_0aece(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_UpperToLowerF32x4AddReduce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_UpperToLowerF32x4AddReduce_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_UpperToLowerF32x4AddReduce_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let SplatKind = simd128_splat_op_kind::kF32x4;
        let AddKind = simd128_binop_op_kind::kF32x4Add;
        let ExtractKind = simd128_extract_lane_op_kind::kF32x4;
        let ShuffleKind = simd128_shuffle_op_kind::kI8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Splat_V_Any_Kind_618da(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V::<Any>::new_T::<FloatWithBits<32>>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Float32Constant_f32_381bd(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    1.0f64 as f32,
                ),
            ),
            SplatKind,
        );
        let first_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Shuffle_V_Simd128_V_Simd128_Kind_u8_ptr_16893(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, input, ShuffleKind, WasmSimdTest_UpperToLowerF32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_1.p() as *const u8);
        let first_add = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, first_shuffle, AddKind);
        let second_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Shuffle_V_Simd128_V_Simd128_Kind_u8_ptr_16893(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, first_add, first_add, ShuffleKind, WasmSimdTest_UpperToLowerF32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_2.p() as *const u8);
        let second_add = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, first_add, second_shuffle, AddKind);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, second_add, ExtractKind, 0).base);
    }
}

pub static WasmSimdTest_UpperToLowerF32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_1: rt::Const<
    [u8; 16],
> = rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 0, 0, 0, 0, 0, 0, 0, 0]);

pub static WasmSimdTest_UpperToLowerF32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_2: rt::Const<
    [u8; 16],
> = rt::Const::new([4, 5, 6, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test),
    pub Setup:
        unsafe fn(*mut WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_vtable {
        destroy: WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_d6a8d(
            test,
            this as *mut ReducerTest,
            1,
            &WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        TestInstance::Run_DeadCodeEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // The first shuffle is not the one we're looking for.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_test_info_() {
    *WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8f66);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AlmostUpperToLowerI16x8AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                54,
            ),
            unique_ptr_8f66::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test>>(
                    TestFactoryImpl::<WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test>::internal_new_7e976(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let SplatKind = simd128_splat_op_kind::kI16x8;
        let AddKind = simd128_binop_op_kind::kI16x8Add;
        let ExtractKind = simd128_extract_lane_op_kind::kI16x8U;
        let ShuffleKind = simd128_shuffle_op_kind::kI8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Splat_V_Any_Kind_618da(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V::<Any>::new_T::<Object>(TestInstance::GetParameter::<Object>(Asm, 0)),
            SplatKind,
        );
        let first_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Shuffle_V_Simd128_V_Simd128_Kind_u8_ptr_16893(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, input, ShuffleKind, WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_TestBody_Lambda_call_TestInstance_almost_upper_to_lower_1.p() as *const u8);
        let first_add = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, first_shuffle, AddKind);
        let second_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Shuffle_V_Simd128_V_Simd128_Kind_u8_ptr_16893(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, first_add, first_add, ShuffleKind, WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_2.p() as *const u8);
        let second_add = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, first_add, second_shuffle, AddKind);
        let third_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Shuffle_V_Simd128_V_Simd128_Kind_u8_ptr_16893(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, second_add, second_add, ShuffleKind, WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_3.p() as *const u8);
        let third_add = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, second_add, third_shuffle, AddKind);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, third_add, ExtractKind, 0).base);
    }
}

pub static WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_TestBody_Lambda_call_TestInstance_almost_upper_to_lower_1: rt::Const<[u8; 16]> = rt::Const::new([0, 0, 8, 9, 10, 11, 12, 13, 14, 15, 0, 0, 0, 0, 0, 0]);

pub static WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_2:
    rt::Const<[u8; 16]> = rt::Const::new([4, 5, 6, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

pub static WasmSimdTest_AlmostUpperToLowerI16x8AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_3:
    rt::Const<[u8; 16]> = rt::Const::new([2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_UpperToLowerI32x4AddReduce_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_UpperToLowerI32x4AddReduce_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_UpperToLowerI32x4AddReduce_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_UpperToLowerI32x4AddReduce_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_UpperToLowerI32x4AddReduce_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_UpperToLowerI32x4AddReduce_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_UpperToLowerI32x4AddReduce_Test),
    pub Setup: unsafe fn(*mut WasmSimdTest_UpperToLowerI32x4AddReduce_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_UpperToLowerI32x4AddReduce_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_UpperToLowerI32x4AddReduce_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_UpperToLowerI32x4AddReduce_Test_vtable {
        destroy: WasmSimdTest_UpperToLowerI32x4AddReduce_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_UpperToLowerI32x4AddReduce_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_UpperToLowerI32x4AddReduce_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_UpperToLowerI32x4AddReduce_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_9d6f5(
            test,
            this as *mut ReducerTest,
            1,
            &WasmSimdTest_UpperToLowerI32x4AddReduce_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        TestInstance::Run_DeadCodeEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_UpperToLowerI32x4AddReduce_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSimdTest_UpperToLowerI32x4AddReduce_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_UpperToLowerI32x4AddReduce_Test_test_info_() {
    *WasmSimdTest_UpperToLowerI32x4AddReduce_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_330e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UpperToLowerI32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                89,
            ),
            unique_ptr_330e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSimdTest_UpperToLowerI32x4AddReduce_Test>>(
                    TestFactoryImpl::<WasmSimdTest_UpperToLowerI32x4AddReduce_Test>::internal_new_2f56f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_UpperToLowerI32x4AddReduce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_UpperToLowerI32x4AddReduce_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_UpperToLowerI32x4AddReduce_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let SplatKind = simd128_splat_op_kind::kI32x4;
        let AddKind = simd128_binop_op_kind::kI32x4Add;
        let ExtractKind = simd128_extract_lane_op_kind::kI32x4;
        let ShuffleKind = simd128_shuffle_op_kind::kI8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Splat_V_Any_Kind_618da(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V::<Any>::new_T::<Object>(TestInstance::GetParameter::<Object>(Asm, 0)),
            SplatKind,
        );
        let first_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Shuffle_V_Simd128_V_Simd128_Kind_u8_ptr_16893(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, input, ShuffleKind, WasmSimdTest_UpperToLowerI32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_1.p() as *const u8);
        let first_add = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, first_shuffle, AddKind);
        let second_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Shuffle_V_Simd128_V_Simd128_Kind_u8_ptr_16893(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, first_add, first_add, ShuffleKind, WasmSimdTest_UpperToLowerI32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_2.p() as *const u8);
        let second_add = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, first_add, second_shuffle, AddKind);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, second_add, ExtractKind, 0).base);
    }
}

pub static WasmSimdTest_UpperToLowerI32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_1: rt::Const<
    [u8; 16],
> = rt::Const::new([8, 9, 10, 11, 12, 13, 14, 15, 0, 0, 0, 0, 0, 0, 0, 0]);

pub static WasmSimdTest_UpperToLowerI32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_2: rt::Const<
    [u8; 16],
> = rt::Const::new([4, 5, 6, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_PairwiseF32x4AddReduce_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_PairwiseF32x4AddReduce_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_PairwiseF32x4AddReduce_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_PairwiseF32x4AddReduce_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_PairwiseF32x4AddReduce_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_PairwiseF32x4AddReduce_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_PairwiseF32x4AddReduce_Test),
    pub Setup: unsafe fn(*mut WasmSimdTest_PairwiseF32x4AddReduce_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_PairwiseF32x4AddReduce_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_PairwiseF32x4AddReduce_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_PairwiseF32x4AddReduce_Test_vtable {
        destroy: WasmSimdTest_PairwiseF32x4AddReduce_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_PairwiseF32x4AddReduce_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_PairwiseF32x4AddReduce_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_PairwiseF32x4AddReduce_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_644ea(
            test,
            this as *mut ReducerTest,
            1,
            &WasmSimdTest_PairwiseF32x4AddReduce_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        TestInstance::Run_DeadCodeEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_PairwiseF32x4AddReduce_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSimdTest_PairwiseF32x4AddReduce_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_PairwiseF32x4AddReduce_Test_test_info_() {
    *WasmSimdTest_PairwiseF32x4AddReduce_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_64cf);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"PairwiseF32x4AddReduce".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_WasmSimdTest(),
                SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                    123,
                ),
                SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                    123,
                ),
                unique_ptr_64cf::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSimdTest_PairwiseF32x4AddReduce_Test>>(
                        TestFactoryImpl::<WasmSimdTest_PairwiseF32x4AddReduce_Test>::internal_new_2a4a1(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmSimdTest_PairwiseF32x4AddReduce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_PairwiseF32x4AddReduce_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_PairwiseF32x4AddReduce_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let SplatKind = simd128_splat_op_kind::kF32x4;
        let AddKind = simd128_binop_op_kind::kF32x4Add;
        let ExtractKind = simd128_extract_lane_op_kind::kF32x4;
        let ShuffleKind = simd128_shuffle_op_kind::kI8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Splat_V_Any_Kind_618da(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V::<Any>::new_T::<FloatWithBits<32>>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Float32Constant_f32_381bd(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    1.0f64 as f32,
                ),
            ),
            SplatKind,
        );
        let first_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Shuffle_V_Simd128_V_Simd128_Kind_u8_ptr_16893(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, input, ShuffleKind, WasmSimdTest_PairwiseF32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_1.p() as *const u8);
        let first_add = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, first_shuffle, AddKind);
        let second_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Shuffle_V_Simd128_V_Simd128_Kind_u8_ptr_16893(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, first_add, first_add, ShuffleKind, WasmSimdTest_PairwiseF32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_2.p() as *const u8);
        let second_add = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, first_add, second_shuffle, AddKind);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, second_add, ExtractKind, 0).base);
    }
}

pub static WasmSimdTest_PairwiseF32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_1: rt::Const<
    [u8; 16],
> = rt::Const::new([4, 5, 6, 7, 0, 0, 0, 0, 12, 13, 14, 15, 0, 0, 0, 0]);

pub static WasmSimdTest_PairwiseF32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_2: rt::Const<
    [u8; 16],
> = rt::Const::new([8, 9, 10, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test),
    pub Setup:
        unsafe fn(*mut WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_vtable {
        destroy: WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_60e98(
            test,
            this as *mut ReducerTest,
            1,
            &WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        TestInstance::Run_DeadCodeEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // There's an additional addition.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_test_info_() {
    *WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_68cd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AlmostPairwiseF32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                157,
            ),
            unique_ptr_68cd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test>>(
                    TestFactoryImpl::<WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test>::internal_new_c67db(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let SplatKind = simd128_splat_op_kind::kF32x4;
        let AddKind = simd128_binop_op_kind::kF32x4Add;
        let ExtractKind = simd128_extract_lane_op_kind::kF32x4;
        let ShuffleKind = simd128_shuffle_op_kind::kI8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Splat_V_Any_Kind_618da(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V::<Any>::new_T::<FloatWithBits<32>>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Float32Constant_f32_381bd(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    1.0f64 as f32,
                ),
            ),
            SplatKind,
        );
        let first_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Shuffle_V_Simd128_V_Simd128_Kind_u8_ptr_16893(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, input, ShuffleKind, WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_1.p() as *const u8);
        let first_add = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, first_shuffle, AddKind);
        let second_shuffle = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Shuffle_V_Simd128_V_Simd128_Kind_u8_ptr_16893(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, first_add, first_add, ShuffleKind, WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_2.p() as *const u8);
        let tricksy_add = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, first_add, first_add, AddKind);
        let second_add = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, tricksy_add, second_shuffle, AddKind);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, second_add, ExtractKind, 0).base);
    }
}

pub static WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_1:
    rt::Const<[u8; 16]> = rt::Const::new([4, 5, 6, 7, 0, 0, 0, 0, 12, 13, 14, 15, 0, 0, 0, 0]);

pub static WasmSimdTest_AlmostPairwiseF32x4AddReduce_Test_TestBody_Lambda_call_TestInstance_upper_to_lower_2:
    rt::Const<[u8; 16]> = rt::Const::new([8, 9, 10, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_SingleExtMulI8Dot_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_SingleExtMulI8Dot_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_SingleExtMulI8Dot_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_SingleExtMulI8Dot_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_SingleExtMulI8Dot_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_SingleExtMulI8Dot_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_SingleExtMulI8Dot_Test),
    pub Setup: unsafe fn(*mut WasmSimdTest_SingleExtMulI8Dot_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_SingleExtMulI8Dot_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_SingleExtMulI8Dot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_SingleExtMulI8Dot_Test_vtable {
        destroy: WasmSimdTest_SingleExtMulI8Dot_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_SingleExtMulI8Dot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_SingleExtMulI8Dot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_SingleExtMulI8Dot_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut converts = __Cr_array_b7f31::<u8, 4> {
            __elems_: [
                simd128_unary_op_kind::kI16x8SConvertI8x16Low,
                simd128_unary_op_kind::kI16x8SConvertI8x16High,
                simd128_unary_op_kind::kI16x8UConvertI8x16Low,
                simd128_unary_op_kind::kI16x8UConvertI8x16High,
            ],
        };
        for mut unop_kind in rt::values(
            __Cr_array_b7f31::<u8, 4>::begin(&raw mut converts).__i_,
            __Cr_array_b7f31::<u8, 4>::end(&raw mut converts).__i_,
        ) {
            rt::local!(test, TestInstance);
            ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_b9005(
                test,
                this as *mut ReducerTest,
                1,
                &WasmSimdTest_SingleExtMulI8Dot_Test_TestBody_Lambda { unop_kind: &raw mut unop_kind },
            );
            let _test = rt::guard(test);
            TestInstance::Run_e7b4(test, FlagValues::turboshaft_trace_reduction.to_bool());
            TestInstance::Run_DeadCodeEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"test.CountOp(Opcode::kSimd128Unary)".as_ptr(),
                    c"2u".as_ptr(),
                    &TestInstance::CountOp(test, opcode::kSimd128Unary),
                    &2,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            213,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_u32(
                    &raw mut gtest_ar,
                    c"test.CountOp(Opcode::kSimd128Binop)".as_ptr(),
                    c"1u".as_ptr(),
                    &TestInstance::CountOp(test, opcode::kSimd128Binop),
                    &1,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            214,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                    return;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_SingleExtMulI8Dot_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSimdTest_SingleExtMulI8Dot_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_SingleExtMulI8Dot_Test_test_info_() {
    *WasmSimdTest_SingleExtMulI8Dot_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c29a_3c29a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleExtMulI8Dot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                188,
            ),
            __Cr_unique_ptr_c29a_3c29a::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<WasmSimdTest_SingleExtMulI8Dot_Test>>(TestFactoryImpl::<
                        WasmSimdTest_SingleExtMulI8Dot_Test,
                    >::internal_new_7f2d9(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_SingleExtMulI8Dot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_SingleExtMulI8Dot_Test_TestBody_Lambda {
    pub unop_kind: *mut Simd128UnaryOp_Kind,
}

impl WasmSimdTest_SingleExtMulI8Dot_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let SplatKind = simd128_splat_op_kind::kI8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Splat_V_Any_Kind_618da(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V::<Any>::new_T::<WordWithBits<32>>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    16,
                ),
            ),
            SplatKind,
        );
        let left = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Unary_V_Simd128_Kind_680e5(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            input,
            *(*this).unop_kind,
        );
        let right =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Unary_V_Simd128_Kind_680e5(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                input,
                *(*this).unop_kind,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, left, right, simd128_binop_op_kind::kI32x4DotI16x8S).base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_AddPairwiseMulI8Dot_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_AddPairwiseMulI8Dot_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_AddPairwiseMulI8Dot_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_AddPairwiseMulI8Dot_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_AddPairwiseMulI8Dot_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_AddPairwiseMulI8Dot_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_AddPairwiseMulI8Dot_Test),
    pub Setup: unsafe fn(*mut WasmSimdTest_AddPairwiseMulI8Dot_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_AddPairwiseMulI8Dot_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_AddPairwiseMulI8Dot_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_AddPairwiseMulI8Dot_Test_vtable {
        destroy: WasmSimdTest_AddPairwiseMulI8Dot_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_AddPairwiseMulI8Dot_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_AddPairwiseMulI8Dot_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_AddPairwiseMulI8Dot_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_1d878(
            test,
            this as *mut ReducerTest,
            1,
            &WasmSimdTest_AddPairwiseMulI8Dot_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_e7b4(test, FlagValues::turboshaft_trace_reduction.to_bool());
        TestInstance::Run_DeadCodeEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Unary)".as_ptr(),
                c"2u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128Unary),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Binop)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128Binop),
                &1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_AddPairwiseMulI8Dot_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSimdTest_AddPairwiseMulI8Dot_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_AddPairwiseMulI8Dot_Test_test_info_() {
    *WasmSimdTest_AddPairwiseMulI8Dot_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2753);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddPairwiseMulI8Dot".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                219,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                219,
            ),
            unique_ptr_2753::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<WasmSimdTest_AddPairwiseMulI8Dot_Test>>(TestFactoryImpl::<
                        WasmSimdTest_AddPairwiseMulI8Dot_Test,
                    >::internal_new_73718(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_AddPairwiseMulI8Dot_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_AddPairwiseMulI8Dot_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_AddPairwiseMulI8Dot_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let SplatKind = simd128_splat_op_kind::kI8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Splat_V_Any_Kind_618da(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V::<Any>::new_T::<WordWithBits<32>>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    16,
                ),
            ),
            SplatKind,
        );
        let left = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Unary_V_Simd128_Kind_680e5(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            input,
            simd128_unary_op_kind::kI16x8SConvertI8x16Low,
        );
        let right =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Unary_V_Simd128_Kind_680e5(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                input,
                simd128_unary_op_kind::kI16x8UConvertI8x16High,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, left, right, simd128_binop_op_kind::kI32x4DotI16x8S).base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test),
    pub Setup: unsafe fn(
        *mut WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_vtable {
        destroy: WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_41d65(
            test,
            this as *mut ReducerTest,
            0,
            &WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        // Running MachineOptimizationReduce to optimize the Extract.
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // Running an empty phase to remove the unused operations.
        TestInstance::Run(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // The Simd256Constant and the Extract should have been eliminated.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd256Constant)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd256Constant),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        324,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd256Extract128Lane)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd256Extract128Lane),
                &0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        // Testing that `low` and `high` have the right value.
        let actual_low: *const u8 = {
            rt::temp!(t_7, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_7.p(), c"low".as_ptr(), rt::zeroed!(allocator<i8>));
            __Cr_array_b7f31::<u8, 16>::data_const(
                &raw const (*TestInstance_CapturedOperation::GetAs::<
                    Simd128ConstantOp,
                    { OperationT::<Simd128ConstantOp>::turboshaft_opcode_ebac3 },
                >(TestInstance::GetCapture(test, t_7.live())))
                .value,
            )
        };
        let actual_high: *const u8 = {
            rt::temp!(t_8, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_8.p(), c"high".as_ptr(), rt::zeroed!(allocator<i8>));
            __Cr_array_b7f31::<u8, 16>::data_const(
                &raw const (*TestInstance_CapturedOperation::GetAs::<
                    Simd128ConstantOp,
                    { OperationT::<Simd128ConstantOp>::turboshaft_opcode_ebac3 },
                >(TestInstance::GetCapture(test, t_8.live())))
                .value,
            )
        };
        for i in 0..kSimd128Size {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_u8(
                    &raw mut gtest_ar,
                    c"expected_low[i]".as_ptr(),
                    c"actual_low[i]".as_ptr(),
                    (WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_TestBody_expected_low.p() as *const u8)
                        .offset(i as isize),
                    actual_low.offset(i as isize),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            339,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_u8(
                    &raw mut gtest_ar,
                    c"expected_high[i]".as_ptr(),
                    c"actual_high[i]".as_ptr(),
                    (WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_TestBody_expected_high.p() as *const u8)
                        .offset(i as isize),
                    actual_high.offset(i as isize),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                            340,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                    return;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_test_info_() {
    *WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a216);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Simd256Extract128Lane_ConstantFolding".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                300,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                300,
            ),
            unique_ptr_a216::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test>>(
                    TestFactoryImpl::<WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test>::internal_new_00f10(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let simd256_cst =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd256Constant_u8_ptr_531a0(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_TestBody_Lambda_call_TestInstance_cst.p()
                    as *const u8,
            );
        let low = V::<WordWithBits<128>>::new_OpIndex(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd256Extract128Lane_V_Simd256_u8_0112e(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                simd256_cst,
                0,
            ),
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"low".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::Capture_T::<WordWithBits<128>>(Asm, low, t_1.live());
        }
        let high = V::<WordWithBits<128>>::new_OpIndex(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd256Extract128Lane_V_Simd256_u8_0112e(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                simd256_cst,
                1,
            ),
        );
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"high".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::Capture_T::<WordWithBits<128>>(Asm, high, t_2.live());
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, high, low, simd128_binop_op_kind::kF16x8Add).base);
    }
}

pub static WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_TestBody_Lambda_call_TestInstance_cst: rt::Const<
    [u8; kSimd256Size as usize],
> = rt::Const::new([
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30,
    31,
]);

/// Testing that `low` and `high` have the right value.
pub static WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_TestBody_expected_low: rt::Const<
    [u8; kSimd128Size as usize],
> = rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);

pub static WasmSimdTest_Simd256Extract128Lane_ConstantFolding_Test_TestBody_expected_high: rt::Const<
    [u8; kSimd128Size as usize],
> = rt::Const::new([16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test),
    pub Setup: unsafe fn(
        *mut WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test_vtable {
        destroy: WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_5c6f1(
            test,
            this as *mut ReducerTest,
            1,
            &WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test_TestBody_Lambda { _empty: 0 },
            true,
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        TestInstance::Run_DeadCodeEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128ExtractLane)".as_ptr(),
                c"4u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128ExtractLane),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        377,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test_test_info_() {
    *WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c2b8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OptimizationCaseAsymmetricalI32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                346,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                346,
            ),
            unique_ptr_c2b8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test>,
                >(TestFactoryImpl::<
                    WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test,
                >::internal_new_28bd6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_OptimizationCaseAsymmetricalI32x4AddReduce_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let SplatKind = simd128_splat_op_kind::kI32x4;
        let ExtractKind = simd128_extract_lane_op_kind::kI32x4;
        // Testing graph like (i.3 ADD (i.2 ADD (i.1 ADD i.0)))
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Splat_V_Any_Kind_618da(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V::<Any>::new_T::<WordWithBits<32>>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    9,
                ),
            ),
            SplatKind,
        );
        let extract1 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 0));
        let extract2 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 1));
        let extract3 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 2));
        let extract4 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 3));
        let add1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(extract1), ConstOrV_Word32_u32::new_Word32(extract2));
        let add2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(add1), ConstOrV_Word32_u32::new_Word32(extract3));
        let add3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(add2), ConstOrV_Word32_u32::new_Word32(extract4));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            add3.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test),
    pub Setup: unsafe fn(
        *mut WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test_vtable {
        destroy: WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_afa15(
            test,
            this as *mut ReducerTest,
            1,
            &WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test_TestBody_Lambda { _empty: 0 },
            true,
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        TestInstance::Run_DeadCodeEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128ExtractLane)".as_ptr(),
                c"4u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128ExtractLane),
                &4,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        412,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test_test_info_() {
    *WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fe85);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OptimizationCaseSymmetricalI32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                381,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                381,
            ),
            unique_ptr_fe85::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test>,
                >(TestFactoryImpl::<
                    WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test,
                >::internal_new_2ff2c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_OptimizationCaseSymmetricalI32x4AddReduce_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let SplatKind = simd128_splat_op_kind::kI32x4;
        let ExtractKind = simd128_extract_lane_op_kind::kI32x4;
        // Testing graph like ((i.3 ADD i.2) ADD (i.1 ADD i.0)))
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Splat_V_Any_Kind_618da(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V::<Any>::new_T::<WordWithBits<32>>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    9,
                ),
            ),
            SplatKind,
        );
        let extract1 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 0));
        let extract2 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 1));
        let extract3 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 2));
        let extract4 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 3));
        let add1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(extract1), ConstOrV_Word32_u32::new_Word32(extract2));
        let add2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(extract3), ConstOrV_Word32_u32::new_Word32(extract4));
        let add3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(add1), ConstOrV_Word32_u32::new_Word32(add2));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            add3.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test),
    pub Setup: unsafe fn(
        *mut WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test_vtable {
        destroy: WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_085d6(
            test,
            this as *mut ReducerTest,
            1,
            &WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test_TestBody_Lambda { _empty: 0 },
            true,
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        TestInstance::Run_DeadCodeEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        447,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test_test_info_() {
    *WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0956_00956);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FailureCaseDuplicateInputsI32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                416,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                416,
            ),
            __Cr_unique_ptr_0956_00956::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test>,
                >(TestFactoryImpl::<
                    WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test,
                >::internal_new_d9af1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_FailureCaseDuplicateInputsI32x4AddReduce_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let SplatKind = simd128_splat_op_kind::kI32x4;
        let ExtractKind = simd128_extract_lane_op_kind::kI32x4;
        // Testing graph like (i.0 ADD (i.0 ADD (i.0 ADD i.0)))
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Splat_V_Any_Kind_618da(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V::<Any>::new_T::<WordWithBits<32>>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    9,
                ),
            ),
            SplatKind,
        );
        let extract1 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 0));
        let extract2 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 0));
        let extract3 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 0));
        let extract4 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 0));
        let add1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(extract1), ConstOrV_Word32_u32::new_Word32(extract2));
        let add2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(add1), ConstOrV_Word32_u32::new_Word32(extract3));
        let add3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(add2), ConstOrV_Word32_u32::new_Word32(extract4));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            add3.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test),
    pub Setup: unsafe fn(
        *mut WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test_vtable {
        destroy: WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_07133(
            test,
            this as *mut ReducerTest,
            1,
            &WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test_TestBody_Lambda { _empty: 0 },
            true,
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        TestInstance::Run_DeadCodeEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        483,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test_test_info_() {
    *WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_864d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FailureCaseDuplicateInputs2I32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                451,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                451,
            ),
            unique_ptr_864d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test>,
                >(TestFactoryImpl::<
                    WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test,
                >::internal_new_6926b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_FailureCaseDuplicateInputs2I32x4AddReduce_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let SplatKind = simd128_splat_op_kind::kI32x4;
        let ExtractKind = simd128_extract_lane_op_kind::kI32x4;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Splat_V_Any_Kind_618da(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V::<Any>::new_T::<WordWithBits<32>>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    9,
                ),
            ),
            SplatKind,
        );
        let extract1 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 0));
        let extract2 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 1));
        let extract3 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 2));
        let extract4 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, ExtractKind, 3));
        let add1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(extract3), ConstOrV_Word32_u32::new_Word32(extract4));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(extract3), ConstOrV_Word32_u32::new_Word32(extract3));
        let add2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(extract2), ConstOrV_Word32_u32::new_Word32(extract1));
        let add3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(extract2), ConstOrV_Word32_u32::new_Word32(add1));
        let add4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(add2), ConstOrV_Word32_u32::new_Word32(add3));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            add4.base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test),
    pub Setup: unsafe fn(
        *mut WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test_vtable {
        destroy: WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_bool_277_abbf8(
            test,
            this as *mut ReducerTest,
            1,
            &WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test_TestBody_Lambda { _empty: 0 },
            true,
        );
        let _test = rt::guard(test);
        TestInstance::Run_MachineOptimizationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        TestInstance::Run_DeadCodeEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Reduce)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128Reduce),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        519,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test_test_info_() {
    *WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9318_e9318);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FailureCaseMixedInputsI32x4AddReduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                487,
            ),
            __Cr_unique_ptr_9318_e9318::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test>>(
                    TestFactoryImpl::<WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test>::internal_new_4375b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_FailureCaseMixedInputsI32x4AddReduce_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let SplatKind = simd128_splat_op_kind::kI32x4;
        let ExtractKind = simd128_extract_lane_op_kind::kI32x4;
        // Testing graph like (i.3 ADD (i.2 ADD (j.1 ADD j.0)))
        let input1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Splat_V_Any_Kind_618da(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V::<Any>::new_T::<WordWithBits<32>>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    9,
                ),
            ),
            SplatKind,
        );
        let input2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Splat_V_Any_Kind_618da(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V::<Any>::new_T::<WordWithBits<32>>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    9,
                ),
            ),
            SplatKind,
        );
        let extract1 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input1, ExtractKind, 0));
        let extract2 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input1, ExtractKind, 1));
        let extract3 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input2, ExtractKind, 2));
        let extract4 = V::<WordWithBits<32>>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_dd2dd(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input2, ExtractKind, 3));
        let add1 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(extract1), ConstOrV_Word32_u32::new_Word32(extract2));
        let add2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(add1), ConstOrV_Word32_u32::new_Word32(extract3));
        let add3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5cf1(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ConstOrV_Word32_u32::new_Word32(add2), ConstOrV_Word32_u32::new_Word32(extract4));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            add3.base,
        );
    }
}

// GVN has to see through the member arrays of {Simd128ConstantOp},
// {Simd128ShuffleOp} and {Simd256ConstantOp}.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_Simd128ConstantValueNumbering_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_Simd128ConstantValueNumbering_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_Simd128ConstantValueNumbering_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_Simd128ConstantValueNumbering_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_Simd128ConstantValueNumbering_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_Simd128ConstantValueNumbering_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_Simd128ConstantValueNumbering_Test),
    pub Setup:
        unsafe fn(*mut WasmSimdTest_Simd128ConstantValueNumbering_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_Simd128ConstantValueNumbering_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_Simd128ConstantValueNumbering_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_Simd128ConstantValueNumbering_Test_vtable {
        destroy: WasmSimdTest_Simd128ConstantValueNumbering_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_Simd128ConstantValueNumbering_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_Simd128ConstantValueNumbering_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_Simd128ConstantValueNumbering_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_bf9d1(
            test,
            this as *mut ReducerTest,
            1,
            &WasmSimdTest_Simd128ConstantValueNumbering_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Constant)".as_ptr(),
                c"2u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128Constant),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        535,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        TestInstance::Run_ValueNumberingReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Constant)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128Constant),
                &1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        537,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_Simd128ConstantValueNumbering_Test_VTABLE.0.0.slots as *const rt::Table;
        // GVN has to see through the member arrays of {Simd128ConstantOp},
        // {Simd128ShuffleOp} and {Simd256ConstantOp}.
    }
}

pub static WasmSimdTest_Simd128ConstantValueNumbering_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_Simd128ConstantValueNumbering_Test_test_info_() {
    *WasmSimdTest_Simd128ConstantValueNumbering_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3640);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Simd128ConstantValueNumbering".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                526,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                526,
            ),
            unique_ptr_3640::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSimdTest_Simd128ConstantValueNumbering_Test>>(
                    TestFactoryImpl::<WasmSimdTest_Simd128ConstantValueNumbering_Test>::internal_new_9c494(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_Simd128ConstantValueNumbering_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_Simd128ConstantValueNumbering_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_Simd128ConstantValueNumbering_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let a = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Constant_u8_ptr_807a6(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            WasmSimdTest_Simd128ConstantValueNumbering_Test_TestBody_Lambda_call_TestInstance_kValue.p() as *const u8,
        );
        let b = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Constant_u8_ptr_807a6(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            WasmSimdTest_Simd128ConstantValueNumbering_Test_TestBody_Lambda_call_TestInstance_kValue.p() as *const u8,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, a, b, simd128_binop_op_kind::kS128Xor).base);
    }
}

pub static WasmSimdTest_Simd128ConstantValueNumbering_Test_TestBody_Lambda_call_TestInstance_kValue: rt::Const<
    [u8; 16],
> = rt::Const::new([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);

/// Counterpart to the test above: distinct constants must not collapse.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test),
    pub Setup: unsafe fn(
        *mut WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_vtable {
        destroy: WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_69048(
            test,
            this as *mut ReducerTest,
            1,
            &WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_ValueNumberingReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Constant)".as_ptr(),
                c"2u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128Constant),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        554,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Counterpart to the test above: distinct constants must not collapse.
    }
}

pub static WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_test_info_() {
    *WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4138_54138);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Simd128ConstantValueNumberingDistinctValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                541,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                541,
            ),
            __Cr_unique_ptr_4138_54138::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test>,
                >(TestFactoryImpl::<
                    WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test,
                >::internal_new_b4721());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        // Differs from {kValue} in the last byte only.
        let a = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Constant_u8_ptr_807a6(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_TestBody_Lambda_call_TestInstance_kValue.p()
                as *const u8,
        );
        let b = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Constant_u8_ptr_807a6(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_TestBody_Lambda_call_TestInstance_kOther.p()
                as *const u8,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, a, b, simd128_binop_op_kind::kS128Xor).base);
    }
}

pub static WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_TestBody_Lambda_call_TestInstance_kValue:
    rt::Const<[u8; 16]> = rt::Const::new([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);

/// Differs from {kValue} in the last byte only.
pub static WasmSimdTest_Simd128ConstantValueNumberingDistinctValues_Test_TestBody_Lambda_call_TestInstance_kOther:
    rt::Const<[u8; 16]> = rt::Const::new([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_Simd128ShuffleValueNumbering_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_Simd128ShuffleValueNumbering_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_Simd128ShuffleValueNumbering_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_Simd128ShuffleValueNumbering_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_Simd128ShuffleValueNumbering_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_Simd128ShuffleValueNumbering_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_Simd128ShuffleValueNumbering_Test),
    pub Setup:
        unsafe fn(*mut WasmSimdTest_Simd128ShuffleValueNumbering_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_Simd128ShuffleValueNumbering_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_Simd128ShuffleValueNumbering_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_Simd128ShuffleValueNumbering_Test_vtable {
        destroy: WasmSimdTest_Simd128ShuffleValueNumbering_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_Simd128ShuffleValueNumbering_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_Simd128ShuffleValueNumbering_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_Simd128ShuffleValueNumbering_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_c8302(
            test,
            this as *mut ReducerTest,
            1,
            &WasmSimdTest_Simd128ShuffleValueNumbering_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Shuffle)".as_ptr(),
                c"3u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128Shuffle),
                &3,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        574,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        TestInstance::Run_ValueNumberingReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        // {a} and {b} collapse; {c} has a different shuffle and stays.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd128Shuffle)".as_ptr(),
                c"2u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd128Shuffle),
                &2,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        577,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_Simd128ShuffleValueNumbering_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSimdTest_Simd128ShuffleValueNumbering_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_Simd128ShuffleValueNumbering_Test_test_info_() {
    *WasmSimdTest_Simd128ShuffleValueNumbering_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_af87);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Simd128ShuffleValueNumbering".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                557,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                557,
            ),
            unique_ptr_af87::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSimdTest_Simd128ShuffleValueNumbering_Test>>(
                    TestFactoryImpl::<WasmSimdTest_Simd128ShuffleValueNumbering_Test>::internal_new_cfa9f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_Simd128ShuffleValueNumbering_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_Simd128ShuffleValueNumbering_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_Simd128ShuffleValueNumbering_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        // Differs in the first byte, which selects from the second operand.
        let ShuffleKind = simd128_shuffle_op_kind::kI8x16;
        let input = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Splat_V_Any_Kind_618da(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            V::<Any>::new_T::<FloatWithBits<32>>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Float32Constant_f32_381bd(
                    &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                    1.0f64 as f32,
                ),
            ),
            simd128_splat_op_kind::kF32x4,
        );
        let a = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Shuffle_V_Simd128_V_Simd128_Kind_u8_ptr_16893(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, input, ShuffleKind, WasmSimdTest_Simd128ShuffleValueNumbering_Test_TestBody_Lambda_call_TestInstance_kShuffle.p() as *const u8);
        let b = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Shuffle_V_Simd128_V_Simd128_Kind_u8_ptr_16893(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, input, ShuffleKind, WasmSimdTest_Simd128ShuffleValueNumbering_Test_TestBody_Lambda_call_TestInstance_kShuffle.p() as *const u8);
        let c = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Shuffle_V_Simd128_V_Simd128_Kind_u8_ptr_16893(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, input, input, ShuffleKind, WasmSimdTest_Simd128ShuffleValueNumbering_Test_TestBody_Lambda_call_TestInstance_kOther.p() as *const u8);
        let ab = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, a, b, simd128_binop_op_kind::kS128Xor);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_09da8(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, ab, c, simd128_binop_op_kind::kS128Xor).base);
    }
}

pub static WasmSimdTest_Simd128ShuffleValueNumbering_Test_TestBody_Lambda_call_TestInstance_kShuffle: rt::Const<
    [u8; 16],
> = rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);

/// Differs in the first byte, which selects from the second operand.
pub static WasmSimdTest_Simd128ShuffleValueNumbering_Test_TestBody_Lambda_call_TestInstance_kOther: rt::Const<
    [u8; 16],
> = rt::Const::new([16, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_Simd256ConstantValueNumbering_Test {
    pub base: WasmSimdTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_Simd256ConstantValueNumbering_Test_vtable {
    pub destroy: unsafe fn(*mut WasmSimdTest_Simd256ConstantValueNumbering_Test),
    pub delete: unsafe fn(*mut WasmSimdTest_Simd256ConstantValueNumbering_Test),
    pub SetUp: unsafe fn(*mut WasmSimdTest_Simd256ConstantValueNumbering_Test),
    pub TearDown: unsafe fn(*mut WasmSimdTest_Simd256ConstantValueNumbering_Test),
    pub TestBody: unsafe fn(*mut WasmSimdTest_Simd256ConstantValueNumbering_Test),
    pub Setup:
        unsafe fn(*mut WasmSimdTest_Simd256ConstantValueNumbering_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmSimdTest_Simd256ConstantValueNumbering_Test_VTABLE: rt::Const<(
    rt::VTable<WasmSimdTest_Simd256ConstantValueNumbering_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSimdTest_Simd256ConstantValueNumbering_Test_vtable {
        destroy: WasmSimdTest_Simd256ConstantValueNumbering_Test::dtor,
        delete: |p0| unsafe {
            WasmSimdTest_Simd256ConstantValueNumbering_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: WasmSimdTest_Simd256ConstantValueNumbering_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmSimdTest_Simd256ConstantValueNumbering_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_ed65e(
            test,
            this as *mut ReducerTest,
            1,
            &WasmSimdTest_Simd256ConstantValueNumbering_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd256Constant)".as_ptr(),
                c"2u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd256Constant),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        591,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        TestInstance::Run_ValueNumberingReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kSimd256Constant)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kSimd256Constant),
                &1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                        593,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmSimdTest::ctor(this as *mut WasmSimdTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmSimdTest_Simd256ConstantValueNumbering_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmSimdTest_Simd256ConstantValueNumbering_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmSimdTest_Simd256ConstantValueNumbering_Test_test_info_() {
    *WasmSimdTest_Simd256ConstantValueNumbering_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3bd3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmSimdTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Simd256ConstantValueNumbering".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_WasmSimdTest(),
            SuiteApiResolver::<WasmSimdTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                581,
            ),
            SuiteApiResolver::<WasmSimdTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/wasm-simd-unittest.cc".as_ptr(),
                581,
            ),
            unique_ptr_3bd3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmSimdTest_Simd256ConstantValueNumbering_Test>>(
                    TestFactoryImpl::<WasmSimdTest_Simd256ConstantValueNumbering_Test>::internal_new_40300(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmSimdTest_Simd256ConstantValueNumbering_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmSimdTest::dtor(this as *mut WasmSimdTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSimdTest_Simd256ConstantValueNumbering_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WasmSimdTest_Simd256ConstantValueNumbering_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let a = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd256Constant_u8_ptr_531a0(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            WasmSimdTest_Simd256ConstantValueNumbering_Test_TestBody_Lambda_call_TestInstance_kValue.p() as *const u8,
        );
        let b = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd256Constant_u8_ptr_531a0(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            WasmSimdTest_Simd256ConstantValueNumbering_Test_TestBody_Lambda_call_TestInstance_kValue.p() as *const u8,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Simd256Binop_V_Simd256_V_Simd256_Kind_6276e(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, a, b, simd256_binop_op_kind::kS256Xor).base);
    }
}

pub static WasmSimdTest_Simd256ConstantValueNumbering_Test_TestBody_Lambda_call_TestInstance_kValue: rt::Const<
    [u8; 32],
> = rt::Const::new([
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
    32,
]);
