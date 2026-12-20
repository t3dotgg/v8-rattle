// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_0893_60893, make_unique_T_712, unique_ptr_35c1, unique_ptr_5bfe};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::string::basic_string;
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitter_c6a5, ReducerBase};
use crate::src::compiler::turboshaft::index::OptionalOpIndex;
use crate::src::compiler::turboshaft::operations::{LoadOp_Kind, opcode};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::objects::Object;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ReducerTest;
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
pub struct ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test_vtable {
    pub destroy: unsafe fn(*mut ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test),
    pub delete: unsafe fn(*mut ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test),
    pub SetUp: unsafe fn(*mut ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test),
    pub TearDown: unsafe fn(*mut ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test),
    pub TestBody: unsafe fn(*mut ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test),
    pub Setup: unsafe fn(
        *mut ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test_VTABLE: rt::Const<(
    rt::VTable<ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test_vtable {
        destroy: ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test::dtor,
        delete: |p0| unsafe {
            ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_72bc1(
            test,
            this as *mut ReducerTest,
            2,
            &ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kStore)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kStore),
                &1,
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        198,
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
                c"test.CountOp(Opcode::kWordBinop)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kWordBinop),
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        TestInstance::Run_LoadStoreSimplificationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kStore)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kStore),
                &1,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kWordBinop)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kWordBinop),
                &0,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test_test_info_() {
    *ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0893_60893);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimplifyAtomicStoreTaggedBaseZeroOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    187,
                );
                t_2.live()
            },
            GetTypeId_ReducerTest(),
            SuiteApiResolver::<ReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                187,
            ),
            SuiteApiResolver::<ReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                187,
            ),
            __Cr_unique_ptr_0893_60893::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test>>(
                    TestFactoryImpl::<ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test>::internal_new_40292(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ReducerTest_SimplifyAtomicStoreTaggedBaseZeroOffset_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let tagged_base = TestInstance::GetParameter::<Object>(Asm, 0).base;
        let index =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_BitcastTaggedToWordPtr_V_Object_b960c(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter::<Object>(Asm, 1),
            )
            .base;
        let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            42,
        )
        .base;
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_44f91(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, tagged_base, OptionalOpIndex::new_OpIndex(index), value, LoadOp_Kind::TaggedBase().Atomic(), MemoryRepresentation::Int32(), kNoWriteBarrier, __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(atomic_memory_order::kSeqCst), 0, 0, false, kTrustedPointerNullTag);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            tagged_base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test_vtable {
    pub destroy: unsafe fn(*mut ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test),
    pub delete: unsafe fn(*mut ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test),
    pub SetUp: unsafe fn(*mut ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test),
    pub TearDown: unsafe fn(*mut ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test),
    pub TestBody: unsafe fn(*mut ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test),
    pub Setup: unsafe fn(
        *mut ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test_VTABLE: rt::Const<(
    rt::VTable<ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test_vtable {
        destroy: ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test::dtor,
        delete: |p0| unsafe {
            ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_c17e6(
            test,
            this as *mut ReducerTest,
            2,
            &ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kStore)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kStore),
                &1,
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        218,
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
                c"test.CountOp(Opcode::kWordBinop)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kWordBinop),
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kShift)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kShift),
                &0,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        TestInstance::Run_LoadStoreSimplificationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kStore)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kStore),
                &1,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kWordBinop)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kWordBinop),
                &0,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kShift)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kShift),
                &0,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test_test_info_() {
    *ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_35c1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimplifyAtomicStoreScaledIndexAndOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    207,
                );
                t_2.live()
            },
            GetTypeId_ReducerTest(),
            SuiteApiResolver::<ReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                207,
            ),
            SuiteApiResolver::<ReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                207,
            ),
            unique_ptr_35c1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test>>(
                    TestFactoryImpl::<ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test>::internal_new_8ce84(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ReducerTest_SimplifyAtomicStoreScaledIndexAndOffset_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let raw_base =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_BitcastTaggedToWordPtr_V_Object_b960c(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter::<Object>(Asm, 0),
            )
            .base;
        let index =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_BitcastTaggedToWordPtr_V_Object_b960c(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter::<Object>(Asm, 1),
            )
            .base;
        let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            42,
        )
        .base;
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_44f91(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, raw_base, OptionalOpIndex::new_OpIndex(index), value, LoadOp_Kind::RawAligned().Atomic(), MemoryRepresentation::Int32(), kNoWriteBarrier, __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(atomic_memory_order::kSeqCst), 16, 2, false, kTrustedPointerNullTag);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            TestInstance::GetParameter::<Object>(Asm, 0).base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test_vtable {
    pub destroy: unsafe fn(*mut ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test),
    pub delete: unsafe fn(*mut ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test),
    pub SetUp: unsafe fn(*mut ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test),
    pub TearDown: unsafe fn(*mut ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test),
    pub TestBody: unsafe fn(*mut ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test),
    pub Setup: unsafe fn(
        *mut ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test_VTABLE: rt::Const<(
    rt::VTable<ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test_vtable {
        destroy: ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test::dtor,
        delete: |p0| unsafe {
            ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_28e11(
            test,
            this as *mut ReducerTest,
            2,
            &ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kStore)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kStore),
                &1,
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        241,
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
                c"test.CountOp(Opcode::kWordBinop)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kWordBinop),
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        TestInstance::Run_LoadStoreSimplificationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kStore)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kStore),
                &1,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kWordBinop)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::CountOp(test, opcode::kWordBinop),
                &1,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        247,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test_test_info_() {
    *ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5bfe);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimplifyAtomicStoreUnencodableOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    229,
                );
                t_2.live()
            },
            GetTypeId_ReducerTest(),
            SuiteApiResolver::<ReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<ReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                229,
            ),
            unique_ptr_5bfe::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test>>(
                    TestFactoryImpl::<ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test>::internal_new_fe167(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ReducerTest_SimplifyAtomicStoreUnencodableOffset_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let raw_base =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_BitcastTaggedToWordPtr_V_Object_b960c(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter::<Object>(Asm, 0),
            )
            .base;
        let index =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_BitcastTaggedToWordPtr_V_Object_b960c(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                TestInstance::GetParameter::<Object>(Asm, 1),
            )
            .base;
        let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Word32Constant_i32_32afa(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            42,
        )
        .base;
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_44f91(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, raw_base, OptionalOpIndex::new_OpIndex(index), value, LoadOp_Kind::RawAligned().Atomic(), MemoryRepresentation::Int32(), kNoWriteBarrier, __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(atomic_memory_order::kSeqCst), i32::MIN, 0, false, kTrustedPointerNullTag);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            TestInstance::GetParameter::<Object>(Asm, 0).base,
        );
    }
}
