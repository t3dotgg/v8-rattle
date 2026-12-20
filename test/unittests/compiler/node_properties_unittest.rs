// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-properties-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1f06_31f06, make_unique_T_712, unique_ptr_5071, unique_ptr_a9b1, unique_ptr_adb1, unique_ptr_f0d9,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::__Cr_tuple_39ed7;
use crate::src::base::flags::Flags;
use crate::src::common::globals::branch_hint;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, branch_semantics};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::copies::lib::tuple::__tuple_impl_cd0d;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::AnyOf_Node_ptr_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_NodePropertiesTest;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAre, ElementsAreMatcher, IsNull, IsNullMatcher, PredicateFormatterFromMatcher,
    PredicateFormatterFromMatcher_3f99, PredicateFormatterFromMatcher_4ab1, VariadicMatcher,
    internal_MakePredicateFormatterFromMatcher_T_1737_827cb,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTest_vtable {
    pub destroy: unsafe fn(*mut NodePropertiesTest),
    pub delete: unsafe fn(*mut NodePropertiesTest),
    pub SetUp: unsafe fn(*mut NodePropertiesTest),
    pub TearDown: unsafe fn(*mut NodePropertiesTest),
    pub TestBody: unsafe fn(*mut NodePropertiesTest),
    pub Setup: unsafe fn(*mut NodePropertiesTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodePropertiesTest_VTABLE: rt::Const<(rt::VTable<NodePropertiesTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodePropertiesTest_vtable {
            destroy: NodePropertiesTest::dtor,
            delete: |p0| unsafe {
                NodePropertiesTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NodePropertiesTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const NodePropertiesTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn NewMockNode(this: *mut Self, op: *const Operator) -> *mut Node {
        Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            op,
            0,
            std::ptr::null::<*mut Node>(),
            false,
        )
    }

    #[inline]
    pub unsafe fn NewMockNode_Operator_ptr_Node_ptr(this: *mut Self, op: *const Operator, n1: *mut Node) -> *mut Node {
        let mut nodes: [*mut Node; 1] = [n1];
        Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            op,
            rt::len(&raw const nodes) as i32,
            &raw mut nodes as *const *mut Node,
            false,
        )
    }

    #[inline]
    pub unsafe fn NewMockNode_Operator_ptr_Node_ptr_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        n1: *mut Node,
        n2: *mut Node,
    ) -> *mut Node {
        let mut nodes: [*mut Node; 2] = [n1, n2];
        Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            op,
            rt::len(&raw const nodes) as i32,
            &raw mut nodes as *const *mut Node,
            false,
        )
    }
}

pub static kMockOperator: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kMockOperator() {
    Operator::ctor(
        kMockOperator.start(),
        IrOpcode::kDead as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        c"MockOperator".as_ptr(),
        0,
        0,
        0,
        1,
        1,
        2,
    );
}

pub static kMockCallOperator: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kMockCallOperator() {
    Operator::ctor(
        kMockCallOperator.start(),
        IrOpcode::kCall as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        c"MockCallOperator".as_ptr(),
        0,
        0,
        0,
        0,
        0,
        2,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTest_ReplaceUses_Test {
    pub base: NodePropertiesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTest_ReplaceUses_Test_vtable {
    pub destroy: unsafe fn(*mut NodePropertiesTest_ReplaceUses_Test),
    pub delete: unsafe fn(*mut NodePropertiesTest_ReplaceUses_Test),
    pub SetUp: unsafe fn(*mut NodePropertiesTest_ReplaceUses_Test),
    pub TearDown: unsafe fn(*mut NodePropertiesTest_ReplaceUses_Test),
    pub TestBody: unsafe fn(*mut NodePropertiesTest_ReplaceUses_Test),
    pub Setup: unsafe fn(*mut NodePropertiesTest_ReplaceUses_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodePropertiesTest_ReplaceUses_Test_VTABLE: rt::Const<(
    rt::VTable<NodePropertiesTest_ReplaceUses_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodePropertiesTest_ReplaceUses_Test_vtable {
        destroy: NodePropertiesTest_ReplaceUses_Test::dtor,
        delete: |p0| unsafe {
            NodePropertiesTest_ReplaceUses_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodePropertiesTest_ReplaceUses_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodePropertiesTest_ReplaceUses_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodePropertiesTest::ctor(this as *mut NodePropertiesTest);
        *(this as *mut *const rt::Table) =
            &raw const NodePropertiesTest_ReplaceUses_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let node = NodePropertiesTest::NewMockNode(this as *mut NodePropertiesTest, kMockOperator.p());
        let effect = NodePropertiesTest::NewMockNode(this as *mut NodePropertiesTest, kMockOperator.p());
        let use_value = NodePropertiesTest::NewMockNode_Operator_ptr_Node_ptr(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::Return(common, 1),
            node,
        );
        let use_effect = NodePropertiesTest::NewMockNode_Operator_ptr_Node_ptr(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::EffectPhi(common, 1),
            node,
        );
        let use_success = NodePropertiesTest::NewMockNode_Operator_ptr_Node_ptr(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::IfSuccess(common),
            node,
        );
        let use_exception = NodePropertiesTest::NewMockNode_Operator_ptr_Node_ptr_Node_ptr(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::IfException(common),
            effect,
            node,
        );
        let r_value = NodePropertiesTest::NewMockNode(this as *mut NodePropertiesTest, kMockOperator.p());
        let r_effect = NodePropertiesTest::NewMockNode(this as *mut NodePropertiesTest, kMockOperator.p());
        let r_success = NodePropertiesTest::NewMockNode(this as *mut NodePropertiesTest, kMockOperator.p());
        let r_exception = NodePropertiesTest::NewMockNode(this as *mut NodePropertiesTest, kMockOperator.p());
        NodeProperties::ReplaceUses(node, r_value, r_effect, r_success, r_exception);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"r_value".as_ptr(),
                c"use_value->InputAt(0)".as_ptr(),
                &raw const r_value,
                &Node::InputAt(use_value, 0),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"r_effect".as_ptr(),
                c"use_effect->InputAt(0)".as_ptr(),
                &raw const r_effect,
                &Node::InputAt(use_effect, 0),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"r_success".as_ptr(),
                c"use_success->InputAt(0)".as_ptr(),
                &raw const r_success,
                &Node::InputAt(use_success, 0),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"r_exception".as_ptr(),
                c"use_exception->InputAt(1)".as_ptr(),
                &raw const r_exception,
                &Node::InputAt(use_exception, 1),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"node->UseCount()".as_ptr(),
                &0,
                &Node::UseCount(node),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"r_value->UseCount()".as_ptr(),
                &1,
                &Node::UseCount(r_value),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"r_effect->UseCount()".as_ptr(),
                &1,
                &Node::UseCount(r_effect),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"r_success->UseCount()".as_ptr(),
                &1,
                &Node::UseCount(r_success),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"r_exception->UseCount()".as_ptr(),
                &1,
                &Node::UseCount(r_exception),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::internal_call_Uses_i8_ptr_Uses_ref_const_1693_7642c(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(ElementsAre::<*mut Node>(use_value)),
                c"r_value->uses()".as_ptr(),
                &Node::uses(r_value),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::internal_call_Uses_i8_ptr_Uses_ref_const_1693_7642c(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(ElementsAre::<*mut Node>(use_effect)),
                c"r_effect->uses()".as_ptr(),
                &Node::uses(r_effect),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::internal_call_Uses_i8_ptr_Uses_ref_const_1693_7642c(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(ElementsAre::<*mut Node>(use_success)),
                c"r_success->uses()".as_ptr(),
                &Node::uses(r_success),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::internal_call_Uses_i8_ptr_Uses_ref_const_1693_7642c(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(ElementsAre::<*mut Node>(use_exception)),
                c"r_exception->uses()".as_ptr(),
                &Node::uses(r_exception),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
    }
}

pub static NodePropertiesTest_ReplaceUses_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodePropertiesTest_ReplaceUses_Test_test_info_() {
    *NodePropertiesTest_ReplaceUses_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_adb1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodePropertiesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReplaceUses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            GetTypeId_NodePropertiesTest(),
            SuiteApiResolver::<NodePropertiesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<NodePropertiesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                47,
            ),
            unique_ptr_adb1::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<NodePropertiesTest_ReplaceUses_Test>>(TestFactoryImpl::<
                        NodePropertiesTest_ReplaceUses_Test,
                    >::internal_new_a01de(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodePropertiesTest_ReplaceUses_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodePropertiesTest::dtor(this as *mut NodePropertiesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTest_FindProjection_Test {
    pub base: NodePropertiesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTest_FindProjection_Test_vtable {
    pub destroy: unsafe fn(*mut NodePropertiesTest_FindProjection_Test),
    pub delete: unsafe fn(*mut NodePropertiesTest_FindProjection_Test),
    pub SetUp: unsafe fn(*mut NodePropertiesTest_FindProjection_Test),
    pub TearDown: unsafe fn(*mut NodePropertiesTest_FindProjection_Test),
    pub TestBody: unsafe fn(*mut NodePropertiesTest_FindProjection_Test),
    pub Setup: unsafe fn(*mut NodePropertiesTest_FindProjection_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodePropertiesTest_FindProjection_Test_VTABLE: rt::Const<(
    rt::VTable<NodePropertiesTest_FindProjection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodePropertiesTest_FindProjection_Test_vtable {
        destroy: NodePropertiesTest_FindProjection_Test::dtor,
        delete: |p0| unsafe {
            NodePropertiesTest_FindProjection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodePropertiesTest_FindProjection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodePropertiesTest_FindProjection_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodePropertiesTest::ctor(this as *mut NodePropertiesTest);
        *(this as *mut *const rt::Table) =
            &raw const NodePropertiesTest_FindProjection_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let start =
            NodePropertiesTest::NewMockNode(this as *mut NodePropertiesTest, CommonOperatorBuilder::Start(common, 1));
        let proj0 = NodePropertiesTest::NewMockNode_Operator_ptr_Node_ptr(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::Projection(common, 0),
            start,
        );
        let proj1 = NodePropertiesTest::NewMockNode_Operator_ptr_Node_ptr(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::Projection(common, 1),
            start,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"proj0".as_ptr(),
                c"NodeProperties::FindProjection(start, 0)".as_ptr(),
                &raw const proj0,
                &NodeProperties::FindProjection(start, 0),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"proj1".as_ptr(),
                c"NodeProperties::FindProjection(start, 1)".as_ptr(),
                &raw const proj1,
                &NodeProperties::FindProjection(start, 1),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<PolymorphicMatcher<IsNullMatcher>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_7686f(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<PolymorphicMatcher<IsNullMatcher>>(IsNull()), c"NodeProperties::FindProjection(start, 2)".as_ptr(), &NodeProperties::FindProjection(start, 2));
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<PolymorphicMatcher<IsNullMatcher>>::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_7686f(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<PolymorphicMatcher<IsNullMatcher>>(IsNull()), c"NodeProperties::FindProjection(start, 1234567890)".as_ptr(), &NodeProperties::FindProjection(start, 1234567890));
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static NodePropertiesTest_FindProjection_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodePropertiesTest_FindProjection_Test_test_info_() {
    *NodePropertiesTest_FindProjection_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5071);
            <basic_string<i8>>::ctor_0(t_1.p(), c"NodePropertiesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FindProjection".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        76,
                    );
                    t_2.live()
                },
                GetTypeId_NodePropertiesTest(),
                SuiteApiResolver::<NodePropertiesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                    76,
                ),
                SuiteApiResolver::<NodePropertiesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                    76,
                ),
                unique_ptr_5071::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodePropertiesTest_FindProjection_Test>>(
                        TestFactoryImpl::<NodePropertiesTest_FindProjection_Test>::internal_new_34b62(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodePropertiesTest_FindProjection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodePropertiesTest::dtor(this as *mut NodePropertiesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTest_CollectControlProjections_Branch_Test {
    pub base: NodePropertiesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTest_CollectControlProjections_Branch_Test_vtable {
    pub destroy: unsafe fn(*mut NodePropertiesTest_CollectControlProjections_Branch_Test),
    pub delete: unsafe fn(*mut NodePropertiesTest_CollectControlProjections_Branch_Test),
    pub SetUp: unsafe fn(*mut NodePropertiesTest_CollectControlProjections_Branch_Test),
    pub TearDown: unsafe fn(*mut NodePropertiesTest_CollectControlProjections_Branch_Test),
    pub TestBody: unsafe fn(*mut NodePropertiesTest_CollectControlProjections_Branch_Test),
    pub Setup: unsafe fn(
        *mut NodePropertiesTest_CollectControlProjections_Branch_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodePropertiesTest_CollectControlProjections_Branch_Test_VTABLE: rt::Const<(
    rt::VTable<NodePropertiesTest_CollectControlProjections_Branch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodePropertiesTest_CollectControlProjections_Branch_Test_vtable {
        destroy: NodePropertiesTest_CollectControlProjections_Branch_Test::dtor,
        delete: |p0| unsafe {
            NodePropertiesTest_CollectControlProjections_Branch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodePropertiesTest_CollectControlProjections_Branch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodePropertiesTest_CollectControlProjections_Branch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodePropertiesTest::ctor(this as *mut NodePropertiesTest);
        *(this as *mut *const rt::Table) =
            &raw const NodePropertiesTest_CollectControlProjections_Branch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut result = rt::room!([*mut Node; 2]);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let branch = NodePropertiesTest::NewMockNode(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::Branch(common, branch_hint::kNone, branch_semantics::kUnspecified),
        );
        let if_false = NodePropertiesTest::NewMockNode_Operator_ptr_Node_ptr(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::IfFalse(common),
            branch,
        );
        let if_true = NodePropertiesTest::NewMockNode_Operator_ptr_Node_ptr(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::IfTrue(common),
            branch,
        );
        NodeProperties::CollectControlProjections(
            branch,
            &raw mut result as *mut *mut Node,
            rt::len(&raw const result),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"if_true".as_ptr(),
                c"result[0]".as_ptr(),
                &raw const if_true,
                &raw const result[0],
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"if_false".as_ptr(),
                c"result[1]".as_ptr(),
                &raw const if_false,
                &raw const result[1],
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static NodePropertiesTest_CollectControlProjections_Branch_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_NodePropertiesTest_CollectControlProjections_Branch_Test_test_info_() {
    *NodePropertiesTest_CollectControlProjections_Branch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a9b1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodePropertiesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CollectControlProjections_Branch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            GetTypeId_NodePropertiesTest(),
            SuiteApiResolver::<NodePropertiesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<NodePropertiesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                88,
            ),
            unique_ptr_a9b1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodePropertiesTest_CollectControlProjections_Branch_Test>>(
                    TestFactoryImpl::<NodePropertiesTest_CollectControlProjections_Branch_Test>::internal_new_b47fb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodePropertiesTest_CollectControlProjections_Branch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodePropertiesTest::dtor(this as *mut NodePropertiesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTest_CollectControlProjections_Call_Test {
    pub base: NodePropertiesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTest_CollectControlProjections_Call_Test_vtable {
    pub destroy: unsafe fn(*mut NodePropertiesTest_CollectControlProjections_Call_Test),
    pub delete: unsafe fn(*mut NodePropertiesTest_CollectControlProjections_Call_Test),
    pub SetUp: unsafe fn(*mut NodePropertiesTest_CollectControlProjections_Call_Test),
    pub TearDown: unsafe fn(*mut NodePropertiesTest_CollectControlProjections_Call_Test),
    pub TestBody: unsafe fn(*mut NodePropertiesTest_CollectControlProjections_Call_Test),
    pub Setup: unsafe fn(
        *mut NodePropertiesTest_CollectControlProjections_Call_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodePropertiesTest_CollectControlProjections_Call_Test_VTABLE: rt::Const<(
    rt::VTable<NodePropertiesTest_CollectControlProjections_Call_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodePropertiesTest_CollectControlProjections_Call_Test_vtable {
        destroy: NodePropertiesTest_CollectControlProjections_Call_Test::dtor,
        delete: |p0| unsafe {
            NodePropertiesTest_CollectControlProjections_Call_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodePropertiesTest_CollectControlProjections_Call_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodePropertiesTest_CollectControlProjections_Call_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodePropertiesTest::ctor(this as *mut NodePropertiesTest);
        *(this as *mut *const rt::Table) =
            &raw const NodePropertiesTest_CollectControlProjections_Call_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut result = rt::room!([*mut Node; 2]);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let call = NodePropertiesTest::NewMockNode(this as *mut NodePropertiesTest, kMockCallOperator.p());
        let if_ex = NodePropertiesTest::NewMockNode_Operator_ptr_Node_ptr_Node_ptr(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::IfException(common),
            call,
            call,
        );
        let if_ok = NodePropertiesTest::NewMockNode_Operator_ptr_Node_ptr(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::IfSuccess(common),
            call,
        );
        NodeProperties::CollectControlProjections(call, &raw mut result as *mut *mut Node, rt::len(&raw const result));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"if_ok".as_ptr(),
                c"result[0]".as_ptr(),
                &raw const if_ok,
                &raw const result[0],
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"if_ex".as_ptr(),
                c"result[1]".as_ptr(),
                &raw const if_ex,
                &raw const result[1],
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static NodePropertiesTest_CollectControlProjections_Call_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_NodePropertiesTest_CollectControlProjections_Call_Test_test_info_() {
    *NodePropertiesTest_CollectControlProjections_Call_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f0d9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodePropertiesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CollectControlProjections_Call".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            GetTypeId_NodePropertiesTest(),
            SuiteApiResolver::<NodePropertiesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<NodePropertiesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                100,
            ),
            unique_ptr_f0d9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodePropertiesTest_CollectControlProjections_Call_Test>>(
                    TestFactoryImpl::<NodePropertiesTest_CollectControlProjections_Call_Test>::internal_new_55bed(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodePropertiesTest_CollectControlProjections_Call_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodePropertiesTest::dtor(this as *mut NodePropertiesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTest_CollectControlProjections_Switch_Test {
    pub base: NodePropertiesTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTest_CollectControlProjections_Switch_Test_vtable {
    pub destroy: unsafe fn(*mut NodePropertiesTest_CollectControlProjections_Switch_Test),
    pub delete: unsafe fn(*mut NodePropertiesTest_CollectControlProjections_Switch_Test),
    pub SetUp: unsafe fn(*mut NodePropertiesTest_CollectControlProjections_Switch_Test),
    pub TearDown: unsafe fn(*mut NodePropertiesTest_CollectControlProjections_Switch_Test),
    pub TestBody: unsafe fn(*mut NodePropertiesTest_CollectControlProjections_Switch_Test),
    pub Setup: unsafe fn(
        *mut NodePropertiesTest_CollectControlProjections_Switch_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodePropertiesTest_CollectControlProjections_Switch_Test_VTABLE: rt::Const<(
    rt::VTable<NodePropertiesTest_CollectControlProjections_Switch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodePropertiesTest_CollectControlProjections_Switch_Test_vtable {
        destroy: NodePropertiesTest_CollectControlProjections_Switch_Test::dtor,
        delete: |p0| unsafe {
            NodePropertiesTest_CollectControlProjections_Switch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodePropertiesTest_CollectControlProjections_Switch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodePropertiesTest_CollectControlProjections_Switch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        NodePropertiesTest::ctor(this as *mut NodePropertiesTest);
        *(this as *mut *const rt::Table) =
            &raw const NodePropertiesTest_CollectControlProjections_Switch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut result = rt::room!([*mut Node; 3]);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let sw =
            NodePropertiesTest::NewMockNode(this as *mut NodePropertiesTest, CommonOperatorBuilder::Switch(common, 3));
        let if_default = NodePropertiesTest::NewMockNode_Operator_ptr_Node_ptr(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::IfDefault(common, branch_hint::kNone),
            sw,
        );
        let if_value1 = NodePropertiesTest::NewMockNode_Operator_ptr_Node_ptr(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::IfValue(common, 1, 0, branch_hint::kNone),
            sw,
        );
        let if_value2 = NodePropertiesTest::NewMockNode_Operator_ptr_Node_ptr(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::IfValue(common, 2, 0, branch_hint::kNone),
            sw,
        );
        NodeProperties::CollectControlProjections(sw, &raw mut result as *mut *mut Node, rt::len(&raw const result));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_4ab1::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_a2e3b(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<VariadicMatcher<*mut Node, __tuple_impl_cd0d>>(
                    AnyOf_Node_ptr_Node_ptr(if_value1, if_value2),
                ),
                c"result[0]".as_ptr(),
                &raw const result[0],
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_4ab1::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_a2e3b(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<VariadicMatcher<*mut Node, __tuple_impl_cd0d>>(
                    AnyOf_Node_ptr_Node_ptr(if_value1, if_value2),
                ),
                c"result[1]".as_ptr(),
                &raw const result[1],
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                &raw mut gtest_ar,
                c"if_default".as_ptr(),
                c"result[2]".as_ptr(),
                &raw const if_default,
                &raw const result[2],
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static NodePropertiesTest_CollectControlProjections_Switch_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_NodePropertiesTest_CollectControlProjections_Switch_Test_test_info_() {
    *NodePropertiesTest_CollectControlProjections_Switch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1f06_31f06);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NodePropertiesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CollectControlProjections_Switch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    112,
                );
                t_2.live()
            },
            GetTypeId_NodePropertiesTest(),
            SuiteApiResolver::<NodePropertiesTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<NodePropertiesTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                112,
            ),
            __Cr_unique_ptr_1f06_31f06::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodePropertiesTest_CollectControlProjections_Switch_Test>>(
                    TestFactoryImpl::<NodePropertiesTest_CollectControlProjections_Switch_Test>::internal_new_e3c7f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodePropertiesTest_CollectControlProjections_Switch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NodePropertiesTest::dtor(this as *mut NodePropertiesTest); }
}
