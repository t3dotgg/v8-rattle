// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc

use crate::lib::memory::{
    UniquePtrStoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitterVariableReducer, ReducerBase};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::operations::{LoadOpKind, OperationT, StoreOp};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::test_::unittests::compiler::turboshaft::call_runtime_unittest::Call;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{CapturedOperation, ReducerTest, TestInstance};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerVariableReducer;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_store_store_elimination_reducer_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducerTest {
    pub base: ReducerTest,
}

impl StoreStoreEliminationReducerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const STORE_STORE_ELIMINATION_REDUCER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducerTestVtable {
    pub destroy: unsafe fn(*mut StoreStoreEliminationReducerTest),
    pub delete: unsafe fn(*mut StoreStoreEliminationReducerTest),
    pub set_up: unsafe fn(*mut StoreStoreEliminationReducerTest),
    pub tear_down: unsafe fn(*mut StoreStoreEliminationReducerTest),
    pub test_body: unsafe fn(*mut StoreStoreEliminationReducerTest),
    pub setup: unsafe fn(*mut StoreStoreEliminationReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STORE_STORE_ELIMINATION_REDUCER_TEST_VTABLE: rt::Const<(
    rt::VTable<StoreStoreEliminationReducerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StoreStoreEliminationReducerTestVtable {
        destroy: StoreStoreEliminationReducerTest::destroy,
        delete: |p0| unsafe {
            StoreStoreEliminationReducerTest::destroy(p0);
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
pub struct StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest {
    pub base: StoreStoreEliminationReducerTest,
}

impl StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                1,
                &StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestTestBodyClosure { _empty: 0 }
            )
        );
        TestInstance::run_store_store_elimination_reducer(test);
        let store0_out: *const CapturedOperation = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"store0".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_capture(test, t.live())
        };
        let store64 = CapturedOperation::get_first::<StoreOp, { OperationT::<StoreOp>::OPCODE as u8 }>(store0_out);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!store64.is_null()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 84,
                            _of: std::marker::PhantomData,
                        },
                        46,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"store64 != nullptr".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<LoadOpKind, LoadOpKind>(
                &raw mut gtest_ar,
                c"store64->kind".as_ptr(),
                c"StoreOp::Kind::TaggedBase()".as_ptr(),
                &raw const (*store64).kind,
                &LoadOpKind::tagged_base(),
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
                        c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc"
                            .as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_7::<MemoryRepresentation>(
                &raw mut gtest_ar,
                c"store64->stored_rep".as_ptr(),
                c"MemoryRepresentation::Uint64()".as_ptr(),
                &raw const (*store64).stored_rep,
                &MemoryRepresentation::uint64(),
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
                        c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc"
                            .as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<WriteBarrierKind, WriteBarrierKind>(
                &raw mut gtest_ar,
                c"store64->write_barrier".as_ptr(),
                c"WriteBarrierKind::kNoWriteBarrier".as_ptr(),
                &raw const (*store64).write_barrier,
                &WriteBarrierKind::NoWriteBarrier,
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
                        c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc"
                            .as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let store1_out: *const CapturedOperation = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"store1".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::get_capture(test, t.live())
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CapturedOperation::is_empty(store1_out)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data:
                                c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc"
                                    .as_ptr(),
                            __size: 84,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"store1_out.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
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
        rt::temp!(t_4, UniquePtrStoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"StoreStoreEliminationReducerTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"MergeObjectInitialzationStore".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_store_store_elimination_reducer_test(),
            SuiteApiResolver::<StoreStoreEliminationReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc".as_ptr(),
                16,
            ),
            SuiteApiResolver::<StoreStoreEliminationReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/store-store-elimination-reducer-unittest.cc".as_ptr(),
                16,
            ),
            UniquePtrStoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest>>(TestFactoryImplVtable::<StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest>::new_store_store_elimination_reducer_test_merge_object_initialzation_store_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestTestBodyClosure {
    pub _empty: u8,
}

impl StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let param0 = TestInstance::get_parameter::<Object>(asm, 0).base;
        let heap_const0 =
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::heap_constant::<Undefined, (), (), ()>(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                FactoryBase::<Factory>::undefined_value(TestInstance::factory(asm) as *mut FactoryBase<Factory>),
            )
            .base;
        let heap_const1 =
            AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::heap_constant::<Null, (), (), ()>(
                &raw mut (*TestInstance::call(asm)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
                FactoryBase::<Factory>::null_value(TestInstance::factory(asm) as *mut FactoryBase<Factory>),
            )
            .base;
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::store(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            param0,
            heap_const0,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::tagged_pointer(),
            WriteBarrierKind::NoWriteBarrier,
            0,
            true,
            TRUSTED_POINTER_NULL_TAG,
        );
        let store0 = Graph::last_operation(AssemblerVariableReducer::output_graph(TestInstance::call(asm)));
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"store0".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::capture(asm, store0, t.live());
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::store(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            param0,
            heap_const1,
            LoadOpKind::tagged_base(),
            MemoryRepresentation::any_tagged(),
            WriteBarrierKind::NoWriteBarrier,
            4,
            true,
            TRUSTED_POINTER_NULL_TAG,
        );
        let store1 = Graph::last_operation(AssemblerVariableReducer::output_graph(TestInstance::call(asm)));
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"store1".as_ptr(), rt::zeroed!(allocator<i8>));
            TestInstance::capture(asm, store1, t.live());
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            param0,
        );
    }
}

impl StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        StoreStoreEliminationReducerTest::construct(this as *mut StoreStoreEliminationReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const STORE_STORE_ELIMINATION_REDUCER_TEST_MERGE_OBJECT_INITIALZATION_STORE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        StoreStoreEliminationReducerTest::destroy(this as *mut StoreStoreEliminationReducerTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestVtable {
    pub destroy: unsafe fn(*mut StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest),
    pub delete: unsafe fn(*mut StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest),
    pub set_up: unsafe fn(*mut StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest),
    pub tear_down: unsafe fn(*mut StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest),
    pub test_body: unsafe fn(*mut StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest),
    pub setup: unsafe fn(
        *mut StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STORE_STORE_ELIMINATION_REDUCER_TEST_MERGE_OBJECT_INITIALZATION_STORE_TEST_VTABLE: rt::Const<(
    rt::VTable<StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestVtable {
        destroy: StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest::destroy,
        delete: |p0| unsafe {
            StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        StoreStoreEliminationReducerTestMergeObjectInitialzationStoreTestTestBodyClosure::call(this, asm)
    }
}
