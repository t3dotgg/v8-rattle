// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-properties-unittest.cc

use crate::lib::memory::{
    UniquePtrNodePropertiesTestCollectControlProjectionsBranchTest,
    UniquePtrNodePropertiesTestCollectControlProjectionsCallTest,
    UniquePtrNodePropertiesTestCollectControlProjectionsSwitchTest, UniquePtrNodePropertiesTestFindProjectionTest,
    UniquePtrNodePropertiesTestReplaceUsesTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::tuple::tuple;
use crate::src::base::flags::Flags;
use crate::src::base::macros::{arraysize, arraysize_2};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::node::{Node, NodeUses};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_node_properties_test;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreMatcher, IsNullMatcher, PredicateFormatterFromMatcher,
    PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher, VariadicMatcher, any_of, elements_are_3, is_null,
    make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl NodePropertiesTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const NODE_PROPERTIES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn new_mock_node(this: *mut Self, op: *const Operator) -> *mut Node {
        Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            op,
            0,
            std::ptr::null::<*mut Node>(),
            false,
        )
    }

    #[inline]
    pub unsafe fn new_mock_node_with_n1(this: *mut Self, op: *const Operator, n1: *mut Node) -> *mut Node {
        let mut nodes: [*mut Node; 1] = [n1];
        Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            op,
            arraysize_2!(nodes),
            &raw mut nodes as *const *mut Node,
            false,
        )
    }

    #[inline]
    pub unsafe fn new_mock_node_with_n1_and_n2(
        this: *mut Self,
        op: *const Operator,
        n1: *mut Node,
        n2: *mut Node,
    ) -> *mut Node {
        let mut nodes: [*mut Node; 2] = [n1, n2];
        Node::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            0,
            op,
            arraysize_2!(nodes),
            &raw mut nodes as *const *mut Node,
            false,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTestVtable {
    pub destroy: unsafe fn(*mut NodePropertiesTest),
    pub delete: unsafe fn(*mut NodePropertiesTest),
    pub set_up: unsafe fn(*mut NodePropertiesTest),
    pub tear_down: unsafe fn(*mut NodePropertiesTest),
    pub test_body: unsafe fn(*mut NodePropertiesTest),
    pub setup: unsafe fn(*mut NodePropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_PROPERTIES_TEST_VTABLE: rt::Const<(rt::VTable<NodePropertiesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodePropertiesTestVtable {
            destroy: NodePropertiesTest::destroy,
            delete: |p0| unsafe {
                NodePropertiesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static MOCK_OPERATOR: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_mock_operator() {
    Operator::construct(
        MOCK_OPERATOR.start(),
        IrOpcodeValue::Dead as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockOperator".as_ptr(),
        0,
        0,
        0,
        1,
        1,
        2,
    );
}

pub static MOCK_CALL_OPERATOR: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_mock_call_operator() {
    Operator::construct(
        MOCK_CALL_OPERATOR.start(),
        IrOpcodeValue::Call as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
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
pub struct NodePropertiesTestReplaceUsesTest {
    pub base: NodePropertiesTest,
}

impl NodePropertiesTestReplaceUsesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let node = NodePropertiesTest::new_mock_node(this as *mut NodePropertiesTest, MOCK_OPERATOR.p());
        let effect = NodePropertiesTest::new_mock_node(this as *mut NodePropertiesTest, MOCK_OPERATOR.p());
        let use_value = NodePropertiesTest::new_mock_node_with_n1(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::return_(common, 1),
            node,
        );
        let use_effect = NodePropertiesTest::new_mock_node_with_n1(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::effect_phi(common, 1),
            node,
        );
        let use_success = NodePropertiesTest::new_mock_node_with_n1(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::if_success(common),
            node,
        );
        let use_exception = NodePropertiesTest::new_mock_node_with_n1_and_n2(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::if_exception(common),
            effect,
            node,
        );
        let r_value = NodePropertiesTest::new_mock_node(this as *mut NodePropertiesTest, MOCK_OPERATOR.p());
        let r_effect = NodePropertiesTest::new_mock_node(this as *mut NodePropertiesTest, MOCK_OPERATOR.p());
        let r_success = NodePropertiesTest::new_mock_node(this as *mut NodePropertiesTest, MOCK_OPERATOR.p());
        let r_exception = NodePropertiesTest::new_mock_node(this as *mut NodePropertiesTest, MOCK_OPERATOR.p());
        NodeProperties::replace_uses(node, r_value, r_effect, r_success, r_exception);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"r_value".as_ptr(),
                c"use_value->InputAt(0)".as_ptr(),
                &raw const r_value,
                &Node::input_at(use_value, 0),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"r_effect".as_ptr(),
                c"use_effect->InputAt(0)".as_ptr(),
                &raw const r_effect,
                &Node::input_at(use_effect, 0),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"r_success".as_ptr(),
                c"use_success->InputAt(0)".as_ptr(),
                &raw const r_success,
                &Node::input_at(use_success, 0),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"r_exception".as_ptr(),
                c"use_exception->InputAt(1)".as_ptr(),
                &raw const r_exception,
                &Node::input_at(use_exception, 1),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"node->UseCount()".as_ptr(),
                &0,
                &Node::use_count(node),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"r_value->UseCount()".as_ptr(),
                &1,
                &Node::use_count(r_value),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"r_effect->UseCount()".as_ptr(),
                &1,
                &Node::use_count(r_effect),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"r_success->UseCount()".as_ptr(),
                &1,
                &Node::use_count(r_success),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"r_exception->UseCount()".as_ptr(),
                &1,
                &Node::use_count(r_exception),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher::call::<
                NodeUses,
                ElementsAreMatcher<tuple<*mut Node>>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut Node>>>(elements_are_3::<
                    *mut Node,
                >(
                    use_value
                )),
                c"r_value->uses()".as_ptr(),
                &Node::uses(r_value),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher::call::<
                NodeUses,
                ElementsAreMatcher<tuple<*mut Node>>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut Node>>>(elements_are_3::<
                    *mut Node,
                >(
                    use_effect
                )),
                c"r_effect->uses()".as_ptr(),
                &Node::uses(r_effect),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher::call::<
                NodeUses,
                ElementsAreMatcher<tuple<*mut Node>>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut Node>>>(elements_are_3::<
                    *mut Node,
                >(
                    use_success
                )),
                c"r_success->uses()".as_ptr(),
                &Node::uses(r_success),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher::call::<
                NodeUses,
                ElementsAreMatcher<tuple<*mut Node>>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*mut Node>>>(elements_are_3::<
                    *mut Node,
                >(
                    use_exception
                )),
                c"r_exception->uses()".as_ptr(),
                &Node::uses(r_exception),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        72,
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
        rt::temp!(t_4, UniquePtrNodePropertiesTestReplaceUsesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodePropertiesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReplaceUses".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_node_properties_test(),
            SuiteApiResolver::<NodePropertiesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<NodePropertiesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                47,
            ),
            UniquePtrNodePropertiesTestReplaceUsesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodePropertiesTestReplaceUsesTest>>(TestFactoryImplVtable::<NodePropertiesTestReplaceUsesTest>::new_node_properties_test_replace_uses_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodePropertiesTestReplaceUsesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodePropertiesTest::construct(this as *mut NodePropertiesTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_PROPERTIES_TEST_REPLACE_USES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodePropertiesTest::destroy(this as *mut NodePropertiesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTestReplaceUsesTestVtable {
    pub destroy: unsafe fn(*mut NodePropertiesTestReplaceUsesTest),
    pub delete: unsafe fn(*mut NodePropertiesTestReplaceUsesTest),
    pub set_up: unsafe fn(*mut NodePropertiesTestReplaceUsesTest),
    pub tear_down: unsafe fn(*mut NodePropertiesTestReplaceUsesTest),
    pub test_body: unsafe fn(*mut NodePropertiesTestReplaceUsesTest),
    pub setup: unsafe fn(*mut NodePropertiesTestReplaceUsesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_PROPERTIES_TEST_REPLACE_USES_TEST_VTABLE: rt::Const<(
    rt::VTable<NodePropertiesTestReplaceUsesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodePropertiesTestReplaceUsesTestVtable {
        destroy: NodePropertiesTestReplaceUsesTest::destroy,
        delete: |p0| unsafe {
            NodePropertiesTestReplaceUsesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodePropertiesTestReplaceUsesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTestFindProjectionTest {
    pub base: NodePropertiesTest,
}

impl NodePropertiesTestFindProjectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let start =
            NodePropertiesTest::new_mock_node(this as *mut NodePropertiesTest, CommonOperatorBuilder::start(common, 1));
        let proj0 = NodePropertiesTest::new_mock_node_with_n1(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::projection(common, 0),
            start,
        );
        let proj1 = NodePropertiesTest::new_mock_node_with_n1(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::projection(common, 1),
            start,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"proj0".as_ptr(),
                c"NodeProperties::FindProjection(start, 0)".as_ptr(),
                &raw const proj0,
                &NodeProperties::find_projection(start, 0),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"proj1".as_ptr(),
                c"NodeProperties::FindProjection(start, 1)".as_ptr(),
                &raw const proj1,
                &NodeProperties::find_projection(start, 1),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<PolymorphicMatcher<IsNullMatcher>>::call::<
                *mut Node,
                PolymorphicMatcher<IsNullMatcher>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<IsNullMatcher>>(is_null()),
                c"NodeProperties::FindProjection(start, 2)".as_ptr(),
                &NodeProperties::find_projection(start, 2),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<PolymorphicMatcher<IsNullMatcher>>::call::<
                *mut Node,
                PolymorphicMatcher<IsNullMatcher>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<IsNullMatcher>>(is_null()),
                c"NodeProperties::FindProjection(start, 1234567890)".as_ptr(),
                &NodeProperties::find_projection(start, 1234567890),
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NODE_PROPERTIES_TEST_FIND_PROJECTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_properties_test_find_projection_test_test_info() {
    *NODE_PROPERTIES_TEST_FIND_PROJECTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodePropertiesTestFindProjectionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodePropertiesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FindProjection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_node_properties_test(),
            SuiteApiResolver::<NodePropertiesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<NodePropertiesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                76,
            ),
            UniquePtrNodePropertiesTestFindProjectionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodePropertiesTestFindProjectionTest>>(TestFactoryImplVtable::<NodePropertiesTestFindProjectionTest>::new_node_properties_test_find_projection_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodePropertiesTestFindProjectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodePropertiesTest::construct(this as *mut NodePropertiesTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_PROPERTIES_TEST_FIND_PROJECTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodePropertiesTest::destroy(this as *mut NodePropertiesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTestFindProjectionTestVtable {
    pub destroy: unsafe fn(*mut NodePropertiesTestFindProjectionTest),
    pub delete: unsafe fn(*mut NodePropertiesTestFindProjectionTest),
    pub set_up: unsafe fn(*mut NodePropertiesTestFindProjectionTest),
    pub tear_down: unsafe fn(*mut NodePropertiesTestFindProjectionTest),
    pub test_body: unsafe fn(*mut NodePropertiesTestFindProjectionTest),
    pub setup: unsafe fn(*mut NodePropertiesTestFindProjectionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_PROPERTIES_TEST_FIND_PROJECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<NodePropertiesTestFindProjectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodePropertiesTestFindProjectionTestVtable {
        destroy: NodePropertiesTestFindProjectionTest::destroy,
        delete: |p0| unsafe {
            NodePropertiesTestFindProjectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodePropertiesTestFindProjectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTestCollectControlProjectionsBranchTest {
    pub base: NodePropertiesTest,
}

impl NodePropertiesTestCollectControlProjectionsBranchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut result = rt::room!([*mut Node; 2]);
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let branch = NodePropertiesTest::new_mock_node(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::branch(common, BranchHint::None, BranchSemantics::Unspecified),
        );
        let if_false = NodePropertiesTest::new_mock_node_with_n1(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::if_false(common),
            branch,
        );
        let if_true = NodePropertiesTest::new_mock_node_with_n1(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::if_true(common),
            branch,
        );
        NodeProperties::collect_control_projections(branch, &raw mut result as *mut *mut Node, arraysize!(result));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"if_true".as_ptr(),
                c"result[0]".as_ptr(),
                &raw const if_true,
                &raw const result[0],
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"if_false".as_ptr(),
                c"result[1]".as_ptr(),
                &raw const if_false,
                &raw const result[1],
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_BRANCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_node_properties_test_collect_control_projections_branch_test_test_info() {
    *NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_BRANCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodePropertiesTestCollectControlProjectionsBranchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodePropertiesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CollectControlProjections_Branch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_node_properties_test(),
            SuiteApiResolver::<NodePropertiesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<NodePropertiesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                88,
            ),
            UniquePtrNodePropertiesTestCollectControlProjectionsBranchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodePropertiesTestCollectControlProjectionsBranchTest>>(TestFactoryImplVtable::<NodePropertiesTestCollectControlProjectionsBranchTest>::new_node_properties_test_collect_control_projections_branch_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodePropertiesTestCollectControlProjectionsBranchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodePropertiesTest::construct(this as *mut NodePropertiesTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_BRANCH_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodePropertiesTest::destroy(this as *mut NodePropertiesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTestCollectControlProjectionsBranchTestVtable {
    pub destroy: unsafe fn(*mut NodePropertiesTestCollectControlProjectionsBranchTest),
    pub delete: unsafe fn(*mut NodePropertiesTestCollectControlProjectionsBranchTest),
    pub set_up: unsafe fn(*mut NodePropertiesTestCollectControlProjectionsBranchTest),
    pub tear_down: unsafe fn(*mut NodePropertiesTestCollectControlProjectionsBranchTest),
    pub test_body: unsafe fn(*mut NodePropertiesTestCollectControlProjectionsBranchTest),
    pub setup:
        unsafe fn(*mut NodePropertiesTestCollectControlProjectionsBranchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_BRANCH_TEST_VTABLE: rt::Const<(
    rt::VTable<NodePropertiesTestCollectControlProjectionsBranchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodePropertiesTestCollectControlProjectionsBranchTestVtable {
        destroy: NodePropertiesTestCollectControlProjectionsBranchTest::destroy,
        delete: |p0| unsafe {
            NodePropertiesTestCollectControlProjectionsBranchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodePropertiesTestCollectControlProjectionsBranchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTestCollectControlProjectionsCallTest {
    pub base: NodePropertiesTest,
}

impl NodePropertiesTestCollectControlProjectionsCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut result = rt::room!([*mut Node; 2]);
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let call = NodePropertiesTest::new_mock_node(this as *mut NodePropertiesTest, MOCK_CALL_OPERATOR.p());
        let if_ex = NodePropertiesTest::new_mock_node_with_n1_and_n2(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::if_exception(common),
            call,
            call,
        );
        let if_ok = NodePropertiesTest::new_mock_node_with_n1(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::if_success(common),
            call,
        );
        NodeProperties::collect_control_projections(call, &raw mut result as *mut *mut Node, arraysize!(result));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"if_ok".as_ptr(),
                c"result[0]".as_ptr(),
                &raw const if_ok,
                &raw const result[0],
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"if_ex".as_ptr(),
                c"result[1]".as_ptr(),
                &raw const if_ex,
                &raw const result[1],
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_node_properties_test_collect_control_projections_call_test_test_info() {
    *NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodePropertiesTestCollectControlProjectionsCallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodePropertiesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CollectControlProjections_Call".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_node_properties_test(),
            SuiteApiResolver::<NodePropertiesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<NodePropertiesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                100,
            ),
            UniquePtrNodePropertiesTestCollectControlProjectionsCallTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodePropertiesTestCollectControlProjectionsCallTest>>(TestFactoryImplVtable::<NodePropertiesTestCollectControlProjectionsCallTest>::new_node_properties_test_collect_control_projections_call_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodePropertiesTestCollectControlProjectionsCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodePropertiesTest::construct(this as *mut NodePropertiesTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_CALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodePropertiesTest::destroy(this as *mut NodePropertiesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTestCollectControlProjectionsCallTestVtable {
    pub destroy: unsafe fn(*mut NodePropertiesTestCollectControlProjectionsCallTest),
    pub delete: unsafe fn(*mut NodePropertiesTestCollectControlProjectionsCallTest),
    pub set_up: unsafe fn(*mut NodePropertiesTestCollectControlProjectionsCallTest),
    pub tear_down: unsafe fn(*mut NodePropertiesTestCollectControlProjectionsCallTest),
    pub test_body: unsafe fn(*mut NodePropertiesTestCollectControlProjectionsCallTest),
    pub setup:
        unsafe fn(*mut NodePropertiesTestCollectControlProjectionsCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<NodePropertiesTestCollectControlProjectionsCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodePropertiesTestCollectControlProjectionsCallTestVtable {
        destroy: NodePropertiesTestCollectControlProjectionsCallTest::destroy,
        delete: |p0| unsafe {
            NodePropertiesTestCollectControlProjectionsCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodePropertiesTestCollectControlProjectionsCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTestCollectControlProjectionsSwitchTest {
    pub base: NodePropertiesTest,
}

impl NodePropertiesTestCollectControlProjectionsSwitchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut result = rt::room!([*mut Node; 3]);
        rt::local!(
            common = CommonOperatorBuilder::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        let sw = NodePropertiesTest::new_mock_node(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::switch(common, 3),
        );
        let if_default = NodePropertiesTest::new_mock_node_with_n1(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::if_default(common, BranchHint::None),
            sw,
        );
        let if_value1 = NodePropertiesTest::new_mock_node_with_n1(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::if_value(common, 1, 0, BranchHint::None),
            sw,
        );
        let if_value2 = NodePropertiesTest::new_mock_node_with_n1(
            this as *mut NodePropertiesTest,
            CommonOperatorBuilder::if_value(common, 2, 0, BranchHint::None),
            sw,
        );
        NodeProperties::collect_control_projections(sw, &raw mut result as *mut *mut Node, arraysize!(result));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<VariadicMatcher<*mut Node>>::call::<
                *mut Node,
                VariadicMatcher<*mut Node>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<VariadicMatcher<*mut Node>>(any_of::<*mut Node>(
                    if_value1, if_value2,
                )),
                c"result[0]".as_ptr(),
                &raw const result[0],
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<VariadicMatcher<*mut Node>>::call::<
                *mut Node,
                VariadicMatcher<*mut Node>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<VariadicMatcher<*mut Node>>(any_of::<*mut Node>(
                    if_value1, if_value2,
                )),
                c"result[1]".as_ptr(),
                &raw const result[1],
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"if_default".as_ptr(),
                c"result[2]".as_ptr(),
                &raw const if_default,
                &raw const result[2],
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
                        c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_SWITCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_node_properties_test_collect_control_projections_switch_test_test_info() {
    *NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_SWITCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodePropertiesTestCollectControlProjectionsSwitchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodePropertiesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CollectControlProjections_Switch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_node_properties_test(),
            SuiteApiResolver::<NodePropertiesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver::<NodePropertiesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-properties-unittest.cc".as_ptr(),
                112,
            ),
            UniquePtrNodePropertiesTestCollectControlProjectionsSwitchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodePropertiesTestCollectControlProjectionsSwitchTest>>(TestFactoryImplVtable::<NodePropertiesTestCollectControlProjectionsSwitchTest>::new_node_properties_test_collect_control_projections_switch_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodePropertiesTestCollectControlProjectionsSwitchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        NodePropertiesTest::construct(this as *mut NodePropertiesTest);
        *(this as *mut *const rt::Table) =
            &raw const NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_SWITCH_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NodePropertiesTest::destroy(this as *mut NodePropertiesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTestCollectControlProjectionsSwitchTestVtable {
    pub destroy: unsafe fn(*mut NodePropertiesTestCollectControlProjectionsSwitchTest),
    pub delete: unsafe fn(*mut NodePropertiesTestCollectControlProjectionsSwitchTest),
    pub set_up: unsafe fn(*mut NodePropertiesTestCollectControlProjectionsSwitchTest),
    pub tear_down: unsafe fn(*mut NodePropertiesTestCollectControlProjectionsSwitchTest),
    pub test_body: unsafe fn(*mut NodePropertiesTestCollectControlProjectionsSwitchTest),
    pub setup:
        unsafe fn(*mut NodePropertiesTestCollectControlProjectionsSwitchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_SWITCH_TEST_VTABLE: rt::Const<(
    rt::VTable<NodePropertiesTestCollectControlProjectionsSwitchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodePropertiesTestCollectControlProjectionsSwitchTestVtable {
        destroy: NodePropertiesTestCollectControlProjectionsSwitchTest::destroy,
        delete: |p0| unsafe {
            NodePropertiesTestCollectControlProjectionsSwitchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodePropertiesTestCollectControlProjectionsSwitchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
