// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc

use crate::lib::memory::{
    UniquePtrReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest,
    UniquePtrReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest,
    UniquePtrReducerTestSimplifyAtomicStoreUnencodableOffsetTest, allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitterVariableReducer, ReducerBase};
use crate::src::compiler::turboshaft::index::OptionalOpIndex;
use crate::src::compiler::turboshaft::operations::{LoadOpKind, Opcode};
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::objects::Object;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::test_::unittests::compiler::turboshaft::call_runtime_unittest::Call;
use crate::test_::unittests::compiler::turboshaft::reducer_test::{ReducerTest, TestInstance};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_reducer_test;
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
pub struct ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest {
    pub base: ReducerTest,
}

impl ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                2,
                &ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestTestBodyClosure { _empty: 0 }
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kStore)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Store),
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        198,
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
                c"test.CountOp(Opcode::kWordBinop)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::WordBinop),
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        TestInstance::run_load_store_simplification_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kStore)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Store),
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        203,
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
                c"test.CountOp(Opcode::kWordBinop)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::WordBinop),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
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
        rt::temp!(t_4, UniquePtrReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimplifyAtomicStoreTaggedBaseZeroOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_reducer_test(),
            SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                187,
            ),
            SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                187,
            ),
            UniquePtrReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest>>(TestFactoryImplVtable::<ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest>::new_reducer_test_simplify_atomic_store_tagged_base_zero_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestTestBodyClosure {
    pub _empty: u8,
}

impl ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let tagged_base = TestInstance::get_parameter::<Object>(asm, 0).base;
        let index = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_tagged_to_word_ptr(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            TestInstance::get_parameter::<Object>(asm, 1),
        )
        .base;
        let value = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            42,
        )
        .base;
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::store_optional_op_index_atomic_memory_order(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            tagged_base,
            OptionalOpIndex::from_op_index(index),
            value,
            LoadOpKind::tagged_base().atomic(),
            MemoryRepresentation::int32(),
            WriteBarrierKind::NoWriteBarrier,
            optional::<u8>::from_v(atomic_memory_order::SEQ_CST),
            0,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            tagged_base,
        );
    }
}

impl ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_TAGGED_BASE_ZERO_OFFSET_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestVtable {
    pub destroy: unsafe fn(*mut ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest),
    pub delete: unsafe fn(*mut ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest),
    pub set_up: unsafe fn(*mut ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest),
    pub tear_down: unsafe fn(*mut ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest),
    pub test_body: unsafe fn(*mut ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest),
    pub setup:
        unsafe fn(*mut ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_TAGGED_BASE_ZERO_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestVtable {
        destroy: ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest::destroy,
        delete: |p0| unsafe {
            ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        ReducerTestSimplifyAtomicStoreTaggedBaseZeroOffsetTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest {
    pub base: ReducerTest,
}

impl ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<
                ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestTestBodyClosure,
            >(
                this as *mut ReducerTest,
                2,
                &ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestTestBodyClosure { _empty: 0 }
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kStore)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Store),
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        218,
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
                c"test.CountOp(Opcode::kWordBinop)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::WordBinop),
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        219,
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
                c"test.CountOp(Opcode::kShift)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Shift),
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        TestInstance::run_load_store_simplification_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kStore)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Store),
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        224,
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
                c"test.CountOp(Opcode::kWordBinop)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::WordBinop),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kShift)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Shift),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_SCALED_INDEX_AND_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_reducer_test_simplify_atomic_store_scaled_index_and_offset_test_test_info() {
    *REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_SCALED_INDEX_AND_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimplifyAtomicStoreScaledIndexAndOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_reducer_test(),
            SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                207,
            ),
            SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                207,
            ),
            UniquePtrReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest>>(TestFactoryImplVtable::<ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest>::new_reducer_test_simplify_atomic_store_scaled_index_and_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestTestBodyClosure {
    pub _empty: u8,
}

impl ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let raw_base = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_tagged_to_word_ptr(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            TestInstance::get_parameter::<Object>(asm, 0),
        )
        .base;
        let index = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_tagged_to_word_ptr(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            TestInstance::get_parameter::<Object>(asm, 1),
        )
        .base;
        let value = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            42,
        )
        .base;
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::store_optional_op_index_atomic_memory_order(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            raw_base,
            OptionalOpIndex::from_op_index(index),
            value,
            LoadOpKind::raw_aligned().atomic(),
            MemoryRepresentation::int32(),
            WriteBarrierKind::NoWriteBarrier,
            optional::<u8>::from_v(atomic_memory_order::SEQ_CST),
            16,
            2,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            TestInstance::get_parameter::<Object>(asm, 0).base,
        );
    }
}

impl ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_SCALED_INDEX_AND_OFFSET_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestVtable {
    pub destroy: unsafe fn(*mut ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest),
    pub delete: unsafe fn(*mut ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest),
    pub set_up: unsafe fn(*mut ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest),
    pub tear_down: unsafe fn(*mut ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest),
    pub test_body: unsafe fn(*mut ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest),
    pub setup:
        unsafe fn(*mut ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_SCALED_INDEX_AND_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestVtable {
        destroy: ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest::destroy,
        delete: |p0| unsafe {
            ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        ReducerTestSimplifyAtomicStoreScaledIndexAndOffsetTestTestBodyClosure::call(this, asm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreUnencodableOffsetTest {
    pub base: ReducerTest,
}

impl ReducerTestSimplifyAtomicStoreUnencodableOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            TestInstance,
            test = ReducerTest::create_from_graph::<ReducerTestSimplifyAtomicStoreUnencodableOffsetTestTestBodyClosure>(
                this as *mut ReducerTest,
                2,
                &ReducerTestSimplifyAtomicStoreUnencodableOffsetTestTestBodyClosure { _empty: 0 }
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kStore)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Store),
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        241,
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
                c"test.CountOp(Opcode::kWordBinop)".as_ptr(),
                c"0u".as_ptr(),
                &TestInstance::count_op(test, Opcode::WordBinop),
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        TestInstance::run_load_store_simplification_reducer(test);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"test.CountOp(Opcode::kStore)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::count_op(test, Opcode::Store),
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
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        246,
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
                c"test.CountOp(Opcode::kWordBinop)".as_ptr(),
                c"1u".as_ptr(),
                &TestInstance::count_op(test, Opcode::WordBinop),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                        247,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_UNENCODABLE_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_reducer_test_simplify_atomic_store_unencodable_offset_test_test_info() {
    *REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_UNENCODABLE_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrReducerTestSimplifyAtomicStoreUnencodableOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ReducerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimplifyAtomicStoreUnencodableOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_reducer_test(),
            SuiteApiResolver::<ReducerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<ReducerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/load-store-address-hoisting-unittest.cc".as_ptr(),
                229,
            ),
            UniquePtrReducerTestSimplifyAtomicStoreUnencodableOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ReducerTestSimplifyAtomicStoreUnencodableOffsetTest>>(TestFactoryImplVtable::<ReducerTestSimplifyAtomicStoreUnencodableOffsetTest>::new_reducer_test_simplify_atomic_store_unencodable_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreUnencodableOffsetTestTestBodyClosure {
    pub _empty: u8,
}

impl ReducerTestSimplifyAtomicStoreUnencodableOffsetTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        let raw_base = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_tagged_to_word_ptr(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            TestInstance::get_parameter::<Object>(asm, 0),
        )
        .base;
        let index = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::bitcast_tagged_to_word_ptr(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            TestInstance::get_parameter::<Object>(asm, 1),
        )
        .base;
        let value = AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::word32_constant_i32(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            42,
        )
        .base;
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::store_optional_op_index_atomic_memory_order(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            raw_base,
            OptionalOpIndex::from_op_index(index),
            value,
            LoadOpKind::raw_aligned().atomic(),
            MemoryRepresentation::int32(),
            WriteBarrierKind::NoWriteBarrier,
            optional::<u8>::from_v(atomic_memory_order::SEQ_CST),
            i32::MIN,
            0,
            false,
            TRUSTED_POINTER_NULL_TAG,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterVariableReducer>>::return_(
            &raw mut (*TestInstance::call(asm)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterVariableReducer>>,
            TestInstance::get_parameter::<Object>(asm, 0).base,
        );
    }
}

impl ReducerTestSimplifyAtomicStoreUnencodableOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ReducerTest::construct(this as *mut ReducerTest);
        *(this as *mut *const rt::Table) =
            &raw const REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_UNENCODABLE_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReducerTest::destroy(this as *mut ReducerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerTestSimplifyAtomicStoreUnencodableOffsetTestVtable {
    pub destroy: unsafe fn(*mut ReducerTestSimplifyAtomicStoreUnencodableOffsetTest),
    pub delete: unsafe fn(*mut ReducerTestSimplifyAtomicStoreUnencodableOffsetTest),
    pub set_up: unsafe fn(*mut ReducerTestSimplifyAtomicStoreUnencodableOffsetTest),
    pub tear_down: unsafe fn(*mut ReducerTestSimplifyAtomicStoreUnencodableOffsetTest),
    pub test_body: unsafe fn(*mut ReducerTestSimplifyAtomicStoreUnencodableOffsetTest),
    pub setup:
        unsafe fn(*mut ReducerTestSimplifyAtomicStoreUnencodableOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static REDUCER_TEST_SIMPLIFY_ATOMIC_STORE_UNENCODABLE_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ReducerTestSimplifyAtomicStoreUnencodableOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReducerTestSimplifyAtomicStoreUnencodableOffsetTestVtable {
        destroy: ReducerTestSimplifyAtomicStoreUnencodableOffsetTest::destroy,
        delete: |p0| unsafe {
            ReducerTestSimplifyAtomicStoreUnencodableOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { ReducerTest::tear_down(p0 as *mut ReducerTest) },
        test_body: ReducerTestSimplifyAtomicStoreUnencodableOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for ReducerTestSimplifyAtomicStoreUnencodableOffsetTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, asm: *mut TestInstance) {
        ReducerTestSimplifyAtomicStoreUnencodableOffsetTestTestBodyClosure::call(this, asm)
    }
}
