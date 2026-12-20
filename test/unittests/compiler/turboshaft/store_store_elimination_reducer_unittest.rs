// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_f90d};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitter_c6a5, ReducerBase};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::operations::{LoadOp_Kind, OperationT, StoreOp};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::write_barrier_kind::kNoWriteBarrier;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{
    ReducerTest, TestInstance, TestInstance_CapturedOperation,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_VariableReducer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_StoreStoreEliminationReducerTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducerTest {
    pub base: ReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducerTest_vtable {
    pub destroy: unsafe fn(*mut StoreStoreEliminationReducerTest),
    pub delete: unsafe fn(*mut StoreStoreEliminationReducerTest),
    pub SetUp: unsafe fn(*mut StoreStoreEliminationReducerTest),
    pub TearDown: unsafe fn(*mut StoreStoreEliminationReducerTest),
    pub TestBody: unsafe fn(*mut StoreStoreEliminationReducerTest),
    pub Setup: unsafe fn(*mut StoreStoreEliminationReducerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StoreStoreEliminationReducerTest_VTABLE: rt::Const<(rt::VTable<StoreStoreEliminationReducerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StoreStoreEliminationReducerTest_vtable {
            destroy: StoreStoreEliminationReducerTest::dtor,
            delete: |p0| unsafe {
                StoreStoreEliminationReducerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StoreStoreEliminationReducerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ReducerTest::ctor(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const StoreStoreEliminationReducerTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReducerTest::dtor(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test {
    pub base: StoreStoreEliminationReducerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test_vtable {
    pub destroy: unsafe fn(*mut StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test),
    pub delete: unsafe fn(*mut StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test),
    pub SetUp: unsafe fn(*mut StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test),
    pub TearDown: unsafe fn(*mut StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test),
    pub TestBody: unsafe fn(*mut StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test),
    pub Setup: unsafe fn(
        *mut StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test_VTABLE: rt::Const<(
    rt::VTable<StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test_vtable {
        destroy: StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test::dtor,
        delete: |p0| unsafe {
            StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { ReducerTest::TearDown(p0 as *mut ReducerTest) },
        TestBody: StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StoreStoreEliminationReducerTest::ctor(this as *mut StoreStoreEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(test, TestInstance);
        ReducerTest::turboshaft_CreateFromGraph_Lambda_i32_Lambda_ref_269_23d5e(
            test,
            this as *mut ReducerTest,
            1,
            &StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test_TestBody_Lambda { _empty: 0 },
        );
        let _test = rt::guard(test);
        TestInstance::Run_StoreStoreEliminationReducer(test, FlagValues::turboshaft_trace_reduction.to_bool());
        let store0_out: *const TestInstance_CapturedOperation = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"store0".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::GetCapture(test, t_1.live())
        };
        let store64 = TestInstance_CapturedOperation::GetFirst::<
            StoreOp,
            { OperationT::<StoreOp>::turboshaft_opcode_41cbd },
        >(store0_out);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!store64.is_null()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 84,
                            _of: std::marker::PhantomData,
                        },
                        46,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"store64 != nullptr".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Kind_Kind_i8_ptr_i8_ptr_Kind_ref_Kind_ref_1415_e126b(
                &raw mut gtest_ar,
                c"store64->kind".as_ptr(),
                c"StoreOp::Kind::TaggedBase()".as_ptr(),
                &raw const (*store64).kind,
                &LoadOp_Kind::TaggedBase(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc"
                            .as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_1a44(
                &raw mut gtest_ar,
                c"store64->stored_rep".as_ptr(),
                c"MemoryRepresentation::Uint64()".as_ptr(),
                &raw const (*store64).stored_rep,
                &MemoryRepresentation::Uint64(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc"
                            .as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_WriteBarrierKind_44fc(
                &raw mut gtest_ar,
                c"store64->write_barrier".as_ptr(),
                c"WriteBarrierKind::kNoWriteBarrier".as_ptr(),
                &raw const (*store64).write_barrier,
                &kNoWriteBarrier,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc"
                            .as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
                return;
            }
        }
        let store1_out: *const TestInstance_CapturedOperation = {
            rt::temp!(t_15, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_15.p(), c"store1".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::GetCapture(test, t_15.live())
        };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(TestInstance_CapturedOperation::IsEmpty(store1_out)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_:
                                c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size_: 84,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"store1_out.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
    }
}

pub static StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test_test_info_() {
    *StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f90d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StoreStoreEliminationReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeObjectInitialzationStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    16,
                );
                t_2.live()
            },
            GetTypeId_StoreStoreEliminationReducerTest(),
            SuiteApiResolver::<StoreStoreEliminationReducerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolver::<StoreStoreEliminationReducerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc".as_ptr(),
                16,
            ),
            unique_ptr_f90d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test>,
                >(TestFactoryImpl::<
                    StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test,
                >::internal_new_9eabf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StoreStoreEliminationReducerTest::dtor(this as *mut StoreStoreEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl StoreStoreEliminationReducerTest_MergeObjectInitialzationStore_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call_TestInstance(this: *const Self, Asm: *mut TestInstance) {
        let param0 = TestInstance::GetParameter::<Object>(Asm, 0).base;
        let heap_const0 =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_HeapConstant_T_2471_3477d::<Undefined>(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                FactoryBase::<Factory>::internal_undefined_value_cd139(
                    TestInstance::factory(Asm) as *mut FactoryBase<Factory>
                ),
            )
            .base;
        let heap_const1 =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_HeapConstant_T_2471_3477d::<Null>(
                &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
                FactoryBase::<Factory>::internal_null_value_df4cf(
                    TestInstance::factory(Asm) as *mut FactoryBase<Factory>
                ),
            )
            .base;
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_96e07(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, param0, heap_const0, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedPointer(), kNoWriteBarrier, 0, true, kTrustedPointerNullTag);
        let store0 = Graph::LastOperation(Assembler_VariableReducer::output_graph(TestInstance::call(Asm)));
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"store0".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::Capture(Asm, store0, t_1.live());
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_96e07(&raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base, param0, heap_const1, LoadOp_Kind::TaggedBase(), MemoryRepresentation::AnyTagged(), kNoWriteBarrier, 4, true, kTrustedPointerNullTag);
        let store1 = Graph::LastOperation(Assembler_VariableReducer::output_graph(TestInstance::call(Asm)));
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"store1".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::Capture(Asm, store1, t_2.live());
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_c6a5>>::turboshaft_Return_OpIndex_16d62(
            &raw mut (*TestInstance::call(Asm)).base_VariableReducer_c677.base.base.base.base,
            param0,
        );
    }
}
