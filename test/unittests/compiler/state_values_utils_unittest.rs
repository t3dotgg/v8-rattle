// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/state-values-utils-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_7078_17078, __Cr_unique_ptr_bee9_6bee9, __Cr_unique_ptr_c60b_cc60b, make_unique_T_712,
    unique_ptr_2737, unique_ptr_4601, unique_ptr_95a9, unique_ptr_e618,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, SparseInputMask};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_operator::JSOperatorBuilder;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::src::compiler::state_values_utils::{StateValuesAccess, StateValuesAccess_iterator, StateValuesCache};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::IsInt32Constant;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MakePredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_StateValuesIteratorTest;
use crate::test_::unittests::test_utils::{TestWithNativeContext, WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest {
    pub base: GraphTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest_vtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTest),
    pub delete: unsafe fn(*mut StateValuesIteratorTest),
    pub SetUp: unsafe fn(*mut StateValuesIteratorTest),
    pub TearDown: unsafe fn(*mut StateValuesIteratorTest),
    pub TestBody: unsafe fn(*mut StateValuesIteratorTest),
    pub Setup: unsafe fn(*mut StateValuesIteratorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StateValuesIteratorTest_VTABLE: rt::Const<(rt::VTable<StateValuesIteratorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StateValuesIteratorTest_vtable {
            destroy: StateValuesIteratorTest::dtor,
            delete: |p0| unsafe {
                StateValuesIteratorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StateValuesIteratorTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 3);
        *(this as *mut *const rt::Table) = &raw const StateValuesIteratorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn StateValuesFromVector(this: *mut Self, nodes: *mut ZoneVector<*mut Node>) -> *mut Node {
        let count = ZoneVector::<*mut Node>::size(nodes) as i32;
        TFGraph::NewNode_i32(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::StateValues(
                GraphTest::common(this as *mut GraphTest),
                count,
                SparseInputMask::Dense(),
            ),
            count,
            if count == 0 { std::ptr::null_mut::<*mut Node>() } else { ZoneVector::<*mut Node>::front(nodes) },
            false,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest_SimpleIteration_Test {
    pub base: StateValuesIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest_SimpleIteration_Test_vtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTest_SimpleIteration_Test),
    pub delete: unsafe fn(*mut StateValuesIteratorTest_SimpleIteration_Test),
    pub SetUp: unsafe fn(*mut StateValuesIteratorTest_SimpleIteration_Test),
    pub TearDown: unsafe fn(*mut StateValuesIteratorTest_SimpleIteration_Test),
    pub TestBody: unsafe fn(*mut StateValuesIteratorTest_SimpleIteration_Test),
    pub Setup: unsafe fn(*mut StateValuesIteratorTest_SimpleIteration_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StateValuesIteratorTest_SimpleIteration_Test_VTABLE: rt::Const<(
    rt::VTable<StateValuesIteratorTest_SimpleIteration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StateValuesIteratorTest_SimpleIteration_Test_vtable {
        destroy: StateValuesIteratorTest_SimpleIteration_Test::dtor,
        delete: |p0| unsafe {
            StateValuesIteratorTest_SimpleIteration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StateValuesIteratorTest_SimpleIteration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StateValuesIteratorTest_SimpleIteration_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StateValuesIteratorTest::ctor(this as *mut StateValuesIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const StateValuesIteratorTest_SimpleIteration_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut inputs = ZoneVector::<*mut Node>::new(WithZoneMixin::<TestWithNativeContext>::zone(
            this as *mut WithZoneMixin<TestWithNativeContext>,
        ));
        let count: i32 = 10;
        for i in 0..count {
            ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                &raw mut inputs,
                &mut GraphTest::Int32Constant(this as *mut GraphTest, i),
            );
        }
        let state_values =
            StateValuesIteratorTest::StateValuesFromVector(this as *mut StateValuesIteratorTest, &raw mut inputs);
        let mut i: i32 = 0;
        let range_1 = StateValuesAccess::new(state_values);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while StateValuesAccess_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let node = StateValuesAccess_iterator::op_deref(&raw mut begin_1);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_3, Matcher_i32);
                    rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_1, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_1.p(), {
                        IsInt32Constant(t_2.p(), {
                            Matcher_i32::ctor(t_3.p(), i);
                            t_3.live()
                        });
                        t_2.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_1.live(), c"node.node".as_ptr(), &raw const node.node);
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            39,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            i = i.wrapping_add(1);
            StateValuesAccess_iterator::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"count".as_ptr(),
                c"i".as_ptr(),
                &raw const count,
                &raw const i,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static StateValuesIteratorTest_SimpleIteration_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StateValuesIteratorTest_SimpleIteration_Test_test_info_() {
    *StateValuesIteratorTest_SimpleIteration_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c60b_cc60b);
        string::ctor_0(t_1.p(), c"StateValuesIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleIteration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            GetTypeId_StateValuesIteratorTest(),
            SuiteApiResolver::<StateValuesIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<StateValuesIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                30,
            ),
            __Cr_unique_ptr_c60b_cc60b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StateValuesIteratorTest_SimpleIteration_Test>>(
                    TestFactoryImpl::<StateValuesIteratorTest_SimpleIteration_Test>::internal_new_3d2f5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StateValuesIteratorTest_SimpleIteration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StateValuesIteratorTest::dtor(this as *mut StateValuesIteratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest_EmptyIteration_Test {
    pub base: StateValuesIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest_EmptyIteration_Test_vtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTest_EmptyIteration_Test),
    pub delete: unsafe fn(*mut StateValuesIteratorTest_EmptyIteration_Test),
    pub SetUp: unsafe fn(*mut StateValuesIteratorTest_EmptyIteration_Test),
    pub TearDown: unsafe fn(*mut StateValuesIteratorTest_EmptyIteration_Test),
    pub TestBody: unsafe fn(*mut StateValuesIteratorTest_EmptyIteration_Test),
    pub Setup: unsafe fn(*mut StateValuesIteratorTest_EmptyIteration_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StateValuesIteratorTest_EmptyIteration_Test_VTABLE: rt::Const<(
    rt::VTable<StateValuesIteratorTest_EmptyIteration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StateValuesIteratorTest_EmptyIteration_Test_vtable {
        destroy: StateValuesIteratorTest_EmptyIteration_Test::dtor,
        delete: |p0| unsafe {
            StateValuesIteratorTest_EmptyIteration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StateValuesIteratorTest_EmptyIteration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StateValuesIteratorTest_EmptyIteration_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StateValuesIteratorTest::ctor(this as *mut StateValuesIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const StateValuesIteratorTest_EmptyIteration_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut inputs = ZoneVector::<*mut Node>::new(WithZoneMixin::<TestWithNativeContext>::zone(
            this as *mut WithZoneMixin<TestWithNativeContext>,
        ));
        let state_values =
            StateValuesIteratorTest::StateValuesFromVector(this as *mut StateValuesIteratorTest, &raw mut inputs);
        let mut empty = true;
        let range_1 = StateValuesAccess::new(state_values);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while StateValuesAccess_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            StateValuesAccess_iterator::op_deref(&raw mut begin_1);
            empty = false;
            StateValuesAccess_iterator::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(empty),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"empty".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static StateValuesIteratorTest_EmptyIteration_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StateValuesIteratorTest_EmptyIteration_Test_test_info_() {
    *StateValuesIteratorTest_EmptyIteration_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2737);
        string::ctor_0(t_1.p(), c"StateValuesIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyIteration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            GetTypeId_StateValuesIteratorTest(),
            SuiteApiResolver::<StateValuesIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<StateValuesIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                46,
            ),
            unique_ptr_2737::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StateValuesIteratorTest_EmptyIteration_Test>>(
                    TestFactoryImpl::<StateValuesIteratorTest_EmptyIteration_Test>::internal_new_94c57(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StateValuesIteratorTest_EmptyIteration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StateValuesIteratorTest::dtor(this as *mut StateValuesIteratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest_NestedIteration_Test {
    pub base: StateValuesIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest_NestedIteration_Test_vtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTest_NestedIteration_Test),
    pub delete: unsafe fn(*mut StateValuesIteratorTest_NestedIteration_Test),
    pub SetUp: unsafe fn(*mut StateValuesIteratorTest_NestedIteration_Test),
    pub TearDown: unsafe fn(*mut StateValuesIteratorTest_NestedIteration_Test),
    pub TestBody: unsafe fn(*mut StateValuesIteratorTest_NestedIteration_Test),
    pub Setup: unsafe fn(*mut StateValuesIteratorTest_NestedIteration_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StateValuesIteratorTest_NestedIteration_Test_VTABLE: rt::Const<(
    rt::VTable<StateValuesIteratorTest_NestedIteration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StateValuesIteratorTest_NestedIteration_Test_vtable {
        destroy: StateValuesIteratorTest_NestedIteration_Test::dtor,
        delete: |p0| unsafe {
            StateValuesIteratorTest_NestedIteration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StateValuesIteratorTest_NestedIteration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StateValuesIteratorTest_NestedIteration_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StateValuesIteratorTest::ctor(this as *mut StateValuesIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const StateValuesIteratorTest_NestedIteration_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut inputs = ZoneVector::<*mut Node>::new(WithZoneMixin::<TestWithNativeContext>::zone(
            this as *mut WithZoneMixin<TestWithNativeContext>,
        ));
        let mut count: i32 = 0;
        for i in 0..8i32 {
            if i == 2 {
                // Single nested in index 2.
                let mut nested_inputs = ZoneVector::<*mut Node>::new(WithZoneMixin::<TestWithNativeContext>::zone(
                    this as *mut WithZoneMixin<TestWithNativeContext>,
                ));
                for _ in 0..8i32 {
                    let v_1 = count;
                    count = v_1.wrapping_add(1);
                    ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                        &raw mut nested_inputs,
                        &mut GraphTest::Int32Constant(this as *mut GraphTest, v_1),
                    );
                }
                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                    &raw mut inputs,
                    &mut StateValuesIteratorTest::StateValuesFromVector(
                        this as *mut StateValuesIteratorTest,
                        &raw mut nested_inputs,
                    ),
                );
            } else if i == 5 {
                // Double nested at index 5.
                let mut nested_inputs = ZoneVector::<*mut Node>::new(WithZoneMixin::<TestWithNativeContext>::zone(
                    this as *mut WithZoneMixin<TestWithNativeContext>,
                ));
                for j in 0..8i32 {
                    if j == 7 {
                        let mut doubly_nested_inputs =
                            ZoneVector::<*mut Node>::new(WithZoneMixin::<TestWithNativeContext>::zone(
                                this as *mut WithZoneMixin<TestWithNativeContext>,
                            ));
                        for _ in 0..2i32 {
                            let v_2 = count;
                            count = v_2.wrapping_add(1);
                            ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                                &raw mut doubly_nested_inputs,
                                &mut GraphTest::Int32Constant(this as *mut GraphTest, v_2),
                            );
                        }
                        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                            &raw mut nested_inputs,
                            &mut StateValuesIteratorTest::StateValuesFromVector(
                                this as *mut StateValuesIteratorTest,
                                &raw mut doubly_nested_inputs,
                            ),
                        );
                    } else {
                        let v_3 = count;
                        count = v_3.wrapping_add(1);
                        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                            &raw mut nested_inputs,
                            &mut GraphTest::Int32Constant(this as *mut GraphTest, v_3),
                        );
                    }
                }
                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                    &raw mut inputs,
                    &mut StateValuesIteratorTest::StateValuesFromVector(
                        this as *mut StateValuesIteratorTest,
                        &raw mut nested_inputs,
                    ),
                );
            } else {
                let v_4 = count;
                count = v_4.wrapping_add(1);
                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                    &raw mut inputs,
                    &mut GraphTest::Int32Constant(this as *mut GraphTest, v_4),
                );
            }
        }
        let state_values =
            StateValuesIteratorTest::StateValuesFromVector(this as *mut StateValuesIteratorTest, &raw mut inputs);
        let mut i: i32 = 0;
        let range_1 = StateValuesAccess::new(state_values);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while StateValuesAccess_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let node = StateValuesAccess_iterator::op_deref(&raw mut begin_1);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_7, Matcher_i32);
                    rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_5, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_5.p(), {
                        IsInt32Constant(t_6.p(), {
                            Matcher_i32::ctor(t_7.p(), i);
                            t_7.live()
                        });
                        t_6.live()
                    });
                    PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_5.live(), c"node.node".as_ptr(), &raw const node.node);
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            91,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            i = i.wrapping_add(1);
            StateValuesAccess_iterator::op_inc(&raw mut begin_1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"count".as_ptr(),
                c"i".as_ptr(),
                &raw const count,
                &raw const i,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static StateValuesIteratorTest_NestedIteration_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StateValuesIteratorTest_NestedIteration_Test_test_info_() {
    *StateValuesIteratorTest_NestedIteration_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e618);
        string::ctor_0(t_1.p(), c"StateValuesIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedIteration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            GetTypeId_StateValuesIteratorTest(),
            SuiteApiResolver::<StateValuesIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<StateValuesIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                58,
            ),
            unique_ptr_e618::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StateValuesIteratorTest_NestedIteration_Test>>(
                    TestFactoryImpl::<StateValuesIteratorTest_NestedIteration_Test>::internal_new_53e9c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StateValuesIteratorTest_NestedIteration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StateValuesIteratorTest::dtor(this as *mut StateValuesIteratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest_TreeFromVector_Test {
    pub base: StateValuesIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest_TreeFromVector_Test_vtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTest_TreeFromVector_Test),
    pub delete: unsafe fn(*mut StateValuesIteratorTest_TreeFromVector_Test),
    pub SetUp: unsafe fn(*mut StateValuesIteratorTest_TreeFromVector_Test),
    pub TearDown: unsafe fn(*mut StateValuesIteratorTest_TreeFromVector_Test),
    pub TestBody: unsafe fn(*mut StateValuesIteratorTest_TreeFromVector_Test),
    pub Setup: unsafe fn(*mut StateValuesIteratorTest_TreeFromVector_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StateValuesIteratorTest_TreeFromVector_Test_VTABLE: rt::Const<(
    rt::VTable<StateValuesIteratorTest_TreeFromVector_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StateValuesIteratorTest_TreeFromVector_Test_vtable {
        destroy: StateValuesIteratorTest_TreeFromVector_Test::dtor,
        delete: |p0| unsafe {
            StateValuesIteratorTest_TreeFromVector_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StateValuesIteratorTest_TreeFromVector_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StateValuesIteratorTest_TreeFromVector_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StateValuesIteratorTest::ctor(this as *mut StateValuesIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const StateValuesIteratorTest_TreeFromVector_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let sizes: [i32; 6] = [0, 1, 2, 100, 5000, 30000];
        for count in rt::values_in(&raw const sizes) {
            let mut count_done = false;
            while !count_done {
                {
                    rt::local!(gtest_trace_100, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_100,
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            100,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<6>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"count".as_ptr() as *const [i8; 6],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                count,
                            ),
                        );
                    }
                    let _gtest_trace_100 = rt::guard(gtest_trace_100);
                    while !count_done {
                        {
                            rt::local!(javascript, JSOperatorBuilder);
                            JSOperatorBuilder::ctor(
                                javascript,
                                WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ),
                            );
                            rt::local!(machine, MachineOperatorBuilder);
                            MachineOperatorBuilder::ctor(
                                machine,
                                WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ),
                                MachineType::PointerRepresentation(),
                                MachineOperatorBuilder::kNoFlags,
                                MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                            );
                            rt::local!(jsgraph, JSGraph);
                            JSGraph::ctor(
                                jsgraph,
                                TestWithNativeContext::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                                    this as *const TestWithNativeContext,
                                ),
                                GraphTest::graph(this as *mut GraphTest),
                                GraphTest::common(this as *mut GraphTest),
                                javascript,
                                std::ptr::null_mut::<SimplifiedOperatorBuilder>(),
                                machine,
                            );
                            let _jsgraph = rt::guard(jsgraph);
                            // Generate the input vector.
                            let mut inputs =
                                ZoneVector::<*mut Node>::new(WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ));
                            for i in 0..count {
                                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                                    &raw mut inputs,
                                    &mut GraphTest::Int32Constant(this as *mut GraphTest, i),
                                );
                            }
                            // Build the tree.
                            rt::local!(builder, StateValuesCache);
                            StateValuesCache::ctor(builder, jsgraph);
                            let values_node = StateValuesCache::GetNodeForValues(
                                builder,
                                if ZoneVector::<*mut Node>::size(&raw const inputs) == 0 {
                                    std::ptr::null_mut::<*mut Node>()
                                } else {
                                    ZoneVector::<*mut Node>::front(&raw mut inputs)
                                },
                                ZoneVector::<*mut Node>::size(&raw const inputs),
                                std::ptr::null::<BytecodeLivenessState>(),
                            );
                            // Check the tree contents with vector.
                            let mut i: i32 = 0;
                            let range_2 = StateValuesAccess::new(values_node);
                            let mut begin_2 = range_2.begin();
                            let end_2 = range_2.end();
                            while StateValuesAccess_iterator::op_ne(&raw const begin_2, &raw const end_2) {
                                let node = StateValuesAccess_iterator::op_deref(&raw mut begin_2);
                                {
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::temp!(t_4, Matcher_i32);
                                        rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                                        rt::temp!(t_2, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                        MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_2.p(), {
                                            IsInt32Constant(t_3.p(), {
                                                Matcher_i32::ctor(t_4.p(), i);
                                                t_4.live()
                                            });
                                            t_3.live()
                                        });
                                        PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_2.live(), c"node.node".as_ptr(), &raw const node.node);
                                    }
                                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                        {
                                            rt::temp!(t_5, Message);
                                            rt::temp!(t_7, AssertHelper);
                                            Message::ctor(t_5.p());
                                            let a_6 = t_5.live() as *const Message;
                                            AssertHelper::ctor(
                                                t_7.p(),
                                                TestPartResult::kNonFatalFailure,
                                                c"../../test/unittests/compiler/state-values-utils-unittest.cc"
                                                    .as_ptr(),
                                                121,
                                                AssertionResult::failure_message(&raw const gtest_ar),
                                            );
                                            AssertHelper::op_assign(t_7.live(), a_6);
                                        }
                                    }
                                }
                                i = i.wrapping_add(1);
                                StateValuesAccess_iterator::op_inc(&raw mut begin_2);
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_usize_usize(
                                    &raw mut gtest_ar,
                                    c"inputs.size()".as_ptr(),
                                    c"static_cast<size_t>(i)".as_ptr(),
                                    &ZoneVector::<*mut Node>::size(&raw const inputs),
                                    &(i as usize),
                                );
                                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                                            124,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                        }
                        count_done = true;
                    }
                }
            }
        }
    }
}

pub static StateValuesIteratorTest_TreeFromVector_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StateValuesIteratorTest_TreeFromVector_Test_test_info_() {
    *StateValuesIteratorTest_TreeFromVector_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_95a9);
        string::ctor_0(t_1.p(), c"StateValuesIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TreeFromVector".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            GetTypeId_StateValuesIteratorTest(),
            SuiteApiResolver::<StateValuesIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<StateValuesIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                98,
            ),
            unique_ptr_95a9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StateValuesIteratorTest_TreeFromVector_Test>>(
                    TestFactoryImpl::<StateValuesIteratorTest_TreeFromVector_Test>::internal_new_70a8c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StateValuesIteratorTest_TreeFromVector_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StateValuesIteratorTest::dtor(this as *mut StateValuesIteratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest_TreeFromVectorWithLiveness_Test {
    pub base: StateValuesIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest_TreeFromVectorWithLiveness_Test_vtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTest_TreeFromVectorWithLiveness_Test),
    pub delete: unsafe fn(*mut StateValuesIteratorTest_TreeFromVectorWithLiveness_Test),
    pub SetUp: unsafe fn(*mut StateValuesIteratorTest_TreeFromVectorWithLiveness_Test),
    pub TearDown: unsafe fn(*mut StateValuesIteratorTest_TreeFromVectorWithLiveness_Test),
    pub TestBody: unsafe fn(*mut StateValuesIteratorTest_TreeFromVectorWithLiveness_Test),
    pub Setup: unsafe fn(
        *mut StateValuesIteratorTest_TreeFromVectorWithLiveness_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StateValuesIteratorTest_TreeFromVectorWithLiveness_Test_VTABLE: rt::Const<(
    rt::VTable<StateValuesIteratorTest_TreeFromVectorWithLiveness_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StateValuesIteratorTest_TreeFromVectorWithLiveness_Test_vtable {
        destroy: StateValuesIteratorTest_TreeFromVectorWithLiveness_Test::dtor,
        delete: |p0| unsafe {
            StateValuesIteratorTest_TreeFromVectorWithLiveness_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StateValuesIteratorTest_TreeFromVectorWithLiveness_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StateValuesIteratorTest_TreeFromVectorWithLiveness_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StateValuesIteratorTest::ctor(this as *mut StateValuesIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const StateValuesIteratorTest_TreeFromVectorWithLiveness_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let sizes: [i32; 6] = [0, 1, 2, 100, 5000, 30000];
        for count in rt::values_in(&raw const sizes) {
            let mut count_done = false;
            while !count_done {
                {
                    rt::local!(gtest_trace_130, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_130,
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            130,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<6>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"count".as_ptr() as *const [i8; 6],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                count,
                            ),
                        );
                    }
                    let _gtest_trace_130 = rt::guard(gtest_trace_130);
                    while !count_done {
                        {
                            rt::local!(javascript, JSOperatorBuilder);
                            JSOperatorBuilder::ctor(
                                javascript,
                                WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ),
                            );
                            rt::local!(machine, MachineOperatorBuilder);
                            MachineOperatorBuilder::ctor(
                                machine,
                                WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ),
                                MachineType::PointerRepresentation(),
                                MachineOperatorBuilder::kNoFlags,
                                MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                            );
                            rt::local!(jsgraph, JSGraph);
                            JSGraph::ctor(
                                jsgraph,
                                TestWithNativeContext::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                                    this as *const TestWithNativeContext,
                                ),
                                GraphTest::graph(this as *mut GraphTest),
                                GraphTest::common(this as *mut GraphTest),
                                javascript,
                                std::ptr::null_mut::<SimplifiedOperatorBuilder>(),
                                machine,
                            );
                            let _jsgraph = rt::guard(jsgraph);
                            // Generate the input vector.
                            let mut inputs =
                                ZoneVector::<*mut Node>::new(WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ));
                            for i in 0..count {
                                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                                    &raw mut inputs,
                                    &mut GraphTest::Int32Constant(this as *mut GraphTest, i),
                                );
                            }
                            // Generate the input liveness.
                            rt::local!(liveness, BytecodeLivenessState);
                            BytecodeLivenessState::ctor(
                                liveness,
                                count,
                                WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ),
                            );
                            for i in 0..count {
                                if i % 3 == 0 {
                                    BytecodeLivenessState::MarkRegisterLive(liveness, i);
                                }
                            }
                            // Build the tree.
                            rt::local!(builder, StateValuesCache);
                            StateValuesCache::ctor(builder, jsgraph);
                            let values_node = StateValuesCache::GetNodeForValues(
                                builder,
                                if ZoneVector::<*mut Node>::size(&raw const inputs) == 0 {
                                    std::ptr::null_mut::<*mut Node>()
                                } else {
                                    ZoneVector::<*mut Node>::front(&raw mut inputs)
                                },
                                ZoneVector::<*mut Node>::size(&raw const inputs),
                                liveness,
                            );
                            // Check the tree contents with vector.
                            let mut i: i32 = 0;
                            let mut it = StateValuesAccess::new(values_node).begin();
                            while !StateValuesAccess_iterator::done(&raw const it) {
                                if BytecodeLivenessState::RegisterIsLive(liveness, i) {
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        {
                                            rt::temp!(t_4, Matcher_i32);
                                            rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                                            rt::temp!(t_2, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_2.p(), {
                                                IsInt32Constant(t_3.p(), {
                                                    Matcher_i32::ctor(t_4.p(), i);
                                                    t_4.live()
                                                });
                                                t_3.live()
                                            });
                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_2.live(), c"it.node()".as_ptr(), &StateValuesAccess_iterator::node(&raw mut it));
                                        }
                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                            {
                                                rt::temp!(t_5, Message);
                                                rt::temp!(t_7, AssertHelper);
                                                Message::ctor(t_5.p());
                                                let a_6 = t_5.live() as *const Message;
                                                AssertHelper::ctor(
                                                    t_7.p(),
                                                    TestPartResult::kNonFatalFailure,
                                                    c"../../test/unittests/compiler/state-values-utils-unittest.cc"
                                                        .as_ptr(),
                                                    161,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::op_assign(t_7.live(), a_6);
                                            }
                                        }
                                    }
                                } else {
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<Node>(
                                            &raw mut gtest_ar,
                                            c"it.node()".as_ptr(),
                                            c"nullptr".as_ptr(),
                                            &StateValuesAccess_iterator::node(&raw mut it),
                                            &std::ptr::null_mut::<rt::c_void>(),
                                        );
                                        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                            {
                                                rt::temp!(t_8, Message);
                                                rt::temp!(t_10, AssertHelper);
                                                Message::ctor(t_8.p());
                                                let a_9 = t_8.live() as *const Message;
                                                AssertHelper::ctor(
                                                    t_10.p(),
                                                    TestPartResult::kNonFatalFailure,
                                                    c"../../test/unittests/compiler/state-values-utils-unittest.cc"
                                                        .as_ptr(),
                                                    163,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::op_assign(t_10.live(), a_9);
                                            }
                                        }
                                    }
                                }
                                i = i.wrapping_add(1);
                                StateValuesAccess_iterator::op_inc(&raw mut it);
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_usize_usize(
                                    &raw mut gtest_ar,
                                    c"inputs.size()".as_ptr(),
                                    c"static_cast<size_t>(i)".as_ptr(),
                                    &ZoneVector::<*mut Node>::size(&raw const inputs),
                                    &(i as usize),
                                );
                                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_11, Message);
                                        rt::temp!(t_13, AssertHelper);
                                        Message::ctor(t_11.p());
                                        let a_12 = t_11.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_13.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                                            167,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_13.live(), a_12);
                                    }
                                }
                            }
                        }
                        count_done = true;
                    }
                }
            }
        }
    }
}

pub static StateValuesIteratorTest_TreeFromVectorWithLiveness_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StateValuesIteratorTest_TreeFromVectorWithLiveness_Test_test_info_() {
    *StateValuesIteratorTest_TreeFromVectorWithLiveness_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7078_17078);
        string::ctor_0(t_1.p(), c"StateValuesIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TreeFromVectorWithLiveness".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    128,
                );
                t_2.live()
            },
            GetTypeId_StateValuesIteratorTest(),
            SuiteApiResolver::<StateValuesIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver::<StateValuesIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                128,
            ),
            __Cr_unique_ptr_7078_17078::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StateValuesIteratorTest_TreeFromVectorWithLiveness_Test>>(
                    TestFactoryImpl::<StateValuesIteratorTest_TreeFromVectorWithLiveness_Test>::internal_new_54f45(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StateValuesIteratorTest_TreeFromVectorWithLiveness_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StateValuesIteratorTest::dtor(this as *mut StateValuesIteratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest_BuildTreeIdentical_Test {
    pub base: StateValuesIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest_BuildTreeIdentical_Test_vtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTest_BuildTreeIdentical_Test),
    pub delete: unsafe fn(*mut StateValuesIteratorTest_BuildTreeIdentical_Test),
    pub SetUp: unsafe fn(*mut StateValuesIteratorTest_BuildTreeIdentical_Test),
    pub TearDown: unsafe fn(*mut StateValuesIteratorTest_BuildTreeIdentical_Test),
    pub TestBody: unsafe fn(*mut StateValuesIteratorTest_BuildTreeIdentical_Test),
    pub Setup:
        unsafe fn(*mut StateValuesIteratorTest_BuildTreeIdentical_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StateValuesIteratorTest_BuildTreeIdentical_Test_VTABLE: rt::Const<(
    rt::VTable<StateValuesIteratorTest_BuildTreeIdentical_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StateValuesIteratorTest_BuildTreeIdentical_Test_vtable {
        destroy: StateValuesIteratorTest_BuildTreeIdentical_Test::dtor,
        delete: |p0| unsafe {
            StateValuesIteratorTest_BuildTreeIdentical_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StateValuesIteratorTest_BuildTreeIdentical_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StateValuesIteratorTest_BuildTreeIdentical_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StateValuesIteratorTest::ctor(this as *mut StateValuesIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const StateValuesIteratorTest_BuildTreeIdentical_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let sizes: [i32; 6] = [0, 1, 2, 100, 5000, 30000];
        for count in rt::values_in(&raw const sizes) {
            let mut count_done = false;
            while !count_done {
                {
                    rt::local!(gtest_trace_173, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_173,
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            173,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<6>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"count".as_ptr() as *const [i8; 6],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                count,
                            ),
                        );
                    }
                    let _gtest_trace_173 = rt::guard(gtest_trace_173);
                    while !count_done {
                        {
                            rt::local!(javascript, JSOperatorBuilder);
                            JSOperatorBuilder::ctor(
                                javascript,
                                WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ),
                            );
                            rt::local!(machine, MachineOperatorBuilder);
                            MachineOperatorBuilder::ctor(
                                machine,
                                WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ),
                                MachineType::PointerRepresentation(),
                                MachineOperatorBuilder::kNoFlags,
                                MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                            );
                            rt::local!(jsgraph, JSGraph);
                            JSGraph::ctor(
                                jsgraph,
                                TestWithNativeContext::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                                    this as *const TestWithNativeContext,
                                ),
                                GraphTest::graph(this as *mut GraphTest),
                                GraphTest::common(this as *mut GraphTest),
                                javascript,
                                std::ptr::null_mut::<SimplifiedOperatorBuilder>(),
                                machine,
                            );
                            let _jsgraph = rt::guard(jsgraph);
                            // Generate the input vector.
                            let mut inputs =
                                ZoneVector::<*mut Node>::new(WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ));
                            for i in 0..count {
                                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                                    &raw mut inputs,
                                    &mut GraphTest::Int32Constant(this as *mut GraphTest, i),
                                );
                            }
                            // Build two trees from the same data.
                            rt::local!(builder, StateValuesCache);
                            StateValuesCache::ctor(builder, jsgraph);
                            let node1 = StateValuesCache::GetNodeForValues(
                                builder,
                                if ZoneVector::<*mut Node>::size(&raw const inputs) == 0 {
                                    std::ptr::null_mut::<*mut Node>()
                                } else {
                                    ZoneVector::<*mut Node>::front(&raw mut inputs)
                                },
                                ZoneVector::<*mut Node>::size(&raw const inputs),
                                std::ptr::null::<BytecodeLivenessState>(),
                            );
                            let node2 = StateValuesCache::GetNodeForValues(
                                builder,
                                if ZoneVector::<*mut Node>::size(&raw const inputs) == 0 {
                                    std::ptr::null_mut::<*mut Node>()
                                } else {
                                    ZoneVector::<*mut Node>::front(&raw mut inputs)
                                },
                                ZoneVector::<*mut Node>::size(&raw const inputs),
                                std::ptr::null::<BytecodeLivenessState>(),
                            );
                            // The trees should be equal since the data was the same.
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                    &raw mut gtest_ar,
                                    c"node1".as_ptr(),
                                    c"node2".as_ptr(),
                                    &raw const node1,
                                    &raw const node2,
                                );
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_4.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                                            195,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_4.live(), a_3);
                                    }
                                }
                            }
                        }
                        count_done = true;
                    }
                }
            }
        }
    }
}

pub static StateValuesIteratorTest_BuildTreeIdentical_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StateValuesIteratorTest_BuildTreeIdentical_Test_test_info_() {
    *StateValuesIteratorTest_BuildTreeIdentical_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_bee9_6bee9);
        string::ctor_0(t_1.p(), c"StateValuesIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BuildTreeIdentical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    171,
                );
                t_2.live()
            },
            GetTypeId_StateValuesIteratorTest(),
            SuiteApiResolver::<StateValuesIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                171,
            ),
            SuiteApiResolver::<StateValuesIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                171,
            ),
            __Cr_unique_ptr_bee9_6bee9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StateValuesIteratorTest_BuildTreeIdentical_Test>>(
                    TestFactoryImpl::<StateValuesIteratorTest_BuildTreeIdentical_Test>::internal_new_59853(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StateValuesIteratorTest_BuildTreeIdentical_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StateValuesIteratorTest::dtor(this as *mut StateValuesIteratorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test {
    pub base: StateValuesIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test_vtable {
    pub destroy: unsafe fn(*mut StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test),
    pub delete: unsafe fn(*mut StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test),
    pub SetUp: unsafe fn(*mut StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test),
    pub TearDown: unsafe fn(*mut StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test),
    pub TestBody: unsafe fn(*mut StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test),
    pub Setup: unsafe fn(
        *mut StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test_VTABLE: rt::Const<(
    rt::VTable<StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test_vtable {
        destroy: StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test::dtor,
        delete: |p0| unsafe {
            StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StateValuesIteratorTest::ctor(this as *mut StateValuesIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let sizes: [i32; 6] = [0, 1, 2, 100, 5000, 30000];
        for count in rt::values_in(&raw const sizes) {
            let mut count_done = false;
            while !count_done {
                {
                    rt::local!(gtest_trace_201, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_201,
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            201,
                            Message::op_shl_i32(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<6>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"count".as_ptr() as *const [i8; 6],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                count,
                            ),
                        );
                    }
                    let _gtest_trace_201 = rt::guard(gtest_trace_201);
                    while !count_done {
                        {
                            rt::local!(javascript, JSOperatorBuilder);
                            JSOperatorBuilder::ctor(
                                javascript,
                                WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ),
                            );
                            rt::local!(machine, MachineOperatorBuilder);
                            MachineOperatorBuilder::ctor(
                                machine,
                                WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ),
                                MachineType::PointerRepresentation(),
                                MachineOperatorBuilder::kNoFlags,
                                MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
                            );
                            rt::local!(jsgraph, JSGraph);
                            JSGraph::ctor(
                                jsgraph,
                                TestWithNativeContext::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                                    this as *const TestWithNativeContext,
                                ),
                                GraphTest::graph(this as *mut GraphTest),
                                GraphTest::common(this as *mut GraphTest),
                                javascript,
                                std::ptr::null_mut::<SimplifiedOperatorBuilder>(),
                                machine,
                            );
                            let _jsgraph = rt::guard(jsgraph);
                            // Generate the input vector.
                            let mut inputs =
                                ZoneVector::<*mut Node>::new(WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ));
                            for i in 0..count {
                                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                                    &raw mut inputs,
                                    &mut GraphTest::Int32Constant(this as *mut GraphTest, i),
                                );
                            }
                            // Generate the input liveness.
                            rt::local!(liveness, BytecodeLivenessState);
                            BytecodeLivenessState::ctor(
                                liveness,
                                count,
                                WithZoneMixin::<TestWithNativeContext>::zone(
                                    this as *mut WithZoneMixin<TestWithNativeContext>,
                                ),
                            );
                            for i in 0..count {
                                if i % 3 == 0 {
                                    BytecodeLivenessState::MarkRegisterLive(liveness, i);
                                }
                            }
                            // Build two trees from the same data.
                            rt::local!(builder, StateValuesCache);
                            StateValuesCache::ctor(builder, jsgraph);
                            let node1 = StateValuesCache::GetNodeForValues(
                                builder,
                                if ZoneVector::<*mut Node>::size(&raw const inputs) == 0 {
                                    std::ptr::null_mut::<*mut Node>()
                                } else {
                                    ZoneVector::<*mut Node>::front(&raw mut inputs)
                                },
                                ZoneVector::<*mut Node>::size(&raw const inputs),
                                liveness,
                            );
                            let node2 = StateValuesCache::GetNodeForValues(
                                builder,
                                if ZoneVector::<*mut Node>::size(&raw const inputs) == 0 {
                                    std::ptr::null_mut::<*mut Node>()
                                } else {
                                    ZoneVector::<*mut Node>::front(&raw mut inputs)
                                },
                                ZoneVector::<*mut Node>::size(&raw const inputs),
                                liveness,
                            );
                            // The trees should be equal since the data was the same.
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                                    &raw mut gtest_ar,
                                    c"node1".as_ptr(),
                                    c"node2".as_ptr(),
                                    &raw const node1,
                                    &raw const node2,
                                );
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_4.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                                            230,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_4.live(), a_3);
                                    }
                                }
                            }
                        }
                        count_done = true;
                    }
                }
            }
        }
    }
}

pub static StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test_test_info_() {
    *StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4601);
        string::ctor_0(t_1.p(), c"StateValuesIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BuildTreeWithLivenessIdentical".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    199,
                );
                t_2.live()
            },
            GetTypeId_StateValuesIteratorTest(),
            SuiteApiResolver::<StateValuesIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<StateValuesIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/state-values-utils-unittest.cc".as_ptr(),
                199,
            ),
            unique_ptr_4601::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test>,
                >(TestFactoryImpl::<
                    StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test,
                >::internal_new_1047b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StateValuesIteratorTest_BuildTreeWithLivenessIdentical_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StateValuesIteratorTest::dtor(this as *mut StateValuesIteratorTest); }
}
