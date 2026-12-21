// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-properties-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrNodePropertiesTestCollectControlProjectionsBranchTest,
    UniquePtrNodePropertiesTestCollectControlProjectionsCallTest,
    UniquePtrNodePropertiesTestCollectControlProjectionsSwitchTest, UniquePtrNodePropertiesTestFindProjectionTest,
    UniquePtrNodePropertiesTestReplaceUsesTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::tuple::{tuple_1, tuple_2};
use crate::src::base::flags::Flags;
use crate::src::base::macros::{arraysize, arraysize_2};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::node::{Node, NodeUses};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_node_properties_test;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    any_of, elements_are_with_matcher, is_null, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_4, expect_eq_5,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTest {
    pub base: TestWithZone,
}

rt::derives!(NodePropertiesTest, base: TestWithZone);

impl NodePropertiesTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn new_mock_node(&self, op: Ptr<Operator>) -> Ptr<Node> {
        Node::make(self.zone(), 0, op, 0, Ptr::null(), false)
    }

    #[inline]
    pub unsafe fn new_mock_node_with_n1(&self, op: Ptr<Operator>, n1: Ptr<Node>) -> Ptr<Node> {
        let mut nodes: [Ptr<Node>; 1] = [n1];
        Node::make(self.zone(), 0, op, arraysize_2!(nodes), nodes.p().cast(), false)
    }

    #[inline]
    pub unsafe fn new_mock_node_with_n1_and_n2(&self, op: Ptr<Operator>, n1: Ptr<Node>, n2: Ptr<Node>) -> Ptr<Node> {
        let mut nodes: [Ptr<Node>; 2] = [n1, n2];
        Node::make(self.zone(), 0, op, arraysize_2!(nodes), nodes.p().cast(), false)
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
        type_info: ptr::null(),
        slots: NodePropertiesTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub static MOCK_OPERATOR: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_mock_operator() {
    MOCK_OPERATOR.start().construct(
        IrOpcodeValue::Dead as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockOperator".p(),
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
    MOCK_CALL_OPERATOR.start().construct(
        IrOpcodeValue::Call as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"MockCallOperator".p(),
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

rt::derives!(NodePropertiesTestReplaceUsesTest, base: NodePropertiesTest);

impl NodePropertiesTestReplaceUsesTest {
    pub unsafe fn test_body(&self) {
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let node = self.new_mock_node(MOCK_OPERATOR.p());
        let effect = self.new_mock_node(MOCK_OPERATOR.p());
        let use_value = self.new_mock_node_with_n1(common.return_(1), node);
        let use_effect = self.new_mock_node_with_n1(common.effect_phi(1), node);
        let use_success = self.new_mock_node_with_n1(common.if_success(), node);
        let use_exception = self.new_mock_node_with_n1_and_n2(common.if_exception(), effect, node);
        let r_value = self.new_mock_node(MOCK_OPERATOR.p());
        let r_effect = self.new_mock_node(MOCK_OPERATOR.p());
        let r_success = self.new_mock_node(MOCK_OPERATOR.p());
        let r_exception = self.new_mock_node(MOCK_OPERATOR.p());
        NodeProperties::replace_uses(node, r_value, r_effect, r_success, r_exception);
        expect_eq_4!(
            r_value.p(),
            Ptr::to(&mut use_value.input_at(0)),
            c"r_value",
            c"use_value->InputAt(0)",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            60
        );
        expect_eq_4!(
            r_effect.p(),
            Ptr::to(&mut use_effect.input_at(0)),
            c"r_effect",
            c"use_effect->InputAt(0)",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            61
        );
        expect_eq_4!(
            r_success.p(),
            Ptr::to(&mut use_success.input_at(0)),
            c"r_success",
            c"use_success->InputAt(0)",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            62
        );
        expect_eq_4!(
            r_exception.p(),
            Ptr::to(&mut use_exception.input_at(1)),
            c"r_exception",
            c"use_exception->InputAt(1)",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            63
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut node.use_count()),
            i32,
            i32,
            c"0",
            c"node->UseCount()",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            64
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut r_value.use_count()),
            i32,
            i32,
            c"1",
            c"r_value->UseCount()",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            65
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut r_effect.use_count()),
            i32,
            i32,
            c"1",
            c"r_effect->UseCount()",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            66
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut r_success.use_count()),
            i32,
            i32,
            c"1",
            c"r_success->UseCount()",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            67
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut r_exception.use_count()),
            i32,
            i32,
            c"1",
            c"r_exception->UseCount()",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            68
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(use_value)).call_2::<NodeUses, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"r_value->uses()".p(), Ptr::to(&mut r_value.uses())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".p(),
                        69,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(use_effect)).call_2::<NodeUses, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"r_effect->uses()".p(), Ptr::to(&mut r_effect.uses())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".p(),
                        70,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(use_success)).call_2::<NodeUses, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"r_success->uses()".p(), Ptr::to(&mut r_success.uses())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".p(),
                        71,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(use_exception)).call_2::<NodeUses, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"r_exception->uses()".p(), Ptr::to(&mut r_exception.uses())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/node-properties-unittest.cc".p(),
                    72,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodePropertiesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ReplaceUses".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-properties-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    47,
                ))
                .0,
            ),
            get_type_id_node_properties_test(),
            SuiteApiResolver::<NodePropertiesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-properties-unittest.cc".p(),
                47,
            ),
            SuiteApiResolver::<NodePropertiesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-properties-unittest.cc".p(),
                47,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodePropertiesTestReplaceUsesTest>(
                    TestFactoryImpl::<NodePropertiesTestReplaceUsesTest>::new_node_properties_test_replace_uses_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodePropertiesTestReplaceUsesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodePropertiesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_PROPERTIES_TEST_REPLACE_USES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodePropertiesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodePropertiesTestReplaceUsesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTestFindProjectionTest {
    pub base: NodePropertiesTest,
}

rt::derives!(NodePropertiesTestFindProjectionTest, base: NodePropertiesTest);

impl NodePropertiesTestFindProjectionTest {
    pub unsafe fn test_body(&self) {
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let start = self.new_mock_node(common.start(1));
        let proj0 = self.new_mock_node_with_n1(common.projection(0), start);
        let proj1 = self.new_mock_node_with_n1(common.projection(1), start);
        expect_eq_4!(
            proj0.p(),
            Ptr::to(&mut NodeProperties::find_projection(start, 0)),
            c"proj0",
            c"NodeProperties::FindProjection(start, 0)",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            81
        );
        expect_eq_4!(
            proj1.p(),
            Ptr::to(&mut NodeProperties::find_projection(start, 1)),
            c"proj1",
            c"NodeProperties::FindProjection(start, 1)",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            82
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(is_null()).call_2::<Ptr<Node>, (), (), 0>(c"NodeProperties::FindProjection(start, 2)".p(), Ptr::to(&mut NodeProperties::find_projection(start, 2))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".p(),
                        83,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(is_null()).call_2::<Ptr<Node>, (), (), 0>(c"NodeProperties::FindProjection(start, 1234567890)".p(), Ptr::to(&mut NodeProperties::find_projection(start, 1234567890))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/node-properties-unittest.cc".p(),
                    84,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static NODE_PROPERTIES_TEST_FIND_PROJECTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_properties_test_find_projection_test_test_info() {
    *NODE_PROPERTIES_TEST_FIND_PROJECTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodePropertiesTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindProjection".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-properties-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 76)).0), get_type_id_node_properties_test(), SuiteApiResolver::<NodePropertiesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-properties-unittest.cc".p(), 76), SuiteApiResolver::<NodePropertiesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-properties-unittest.cc".p(), 76), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodePropertiesTestFindProjectionTest>(TestFactoryImpl::<NodePropertiesTestFindProjectionTest>::new_node_properties_test_find_projection_test())).0).release().cast())
    };
}

impl NodePropertiesTestFindProjectionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodePropertiesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_PROPERTIES_TEST_FIND_PROJECTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodePropertiesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodePropertiesTestFindProjectionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTestCollectControlProjectionsBranchTest {
    pub base: NodePropertiesTest,
}

rt::derives!(NodePropertiesTestCollectControlProjectionsBranchTest, base: NodePropertiesTest);

impl NodePropertiesTestCollectControlProjectionsBranchTest {
    pub unsafe fn test_body(&self) {
        let mut result = rt::room!([Ptr<Node>; 2]);
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let branch = self.new_mock_node(common.branch(BranchHint::None, BranchSemantics::Unspecified));
        let if_false = self.new_mock_node_with_n1(common.if_false(), branch);
        let if_true = self.new_mock_node_with_n1(common.if_true(), branch);
        NodeProperties::collect_control_projections(branch, result.p().cast(), arraysize!(result));
        expect_eq_4!(
            if_true.p(),
            result[0].p(),
            c"if_true",
            c"result[0]",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            95
        );
        expect_eq_5!(
            if_false.p(),
            result[1].p(),
            c"if_false",
            c"result[1]",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            96
        );
    }
}

pub static NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_BRANCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_node_properties_test_collect_control_projections_branch_test_test_info() {
    *NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_BRANCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodePropertiesTest".p(), rt::zeroed!(allocator<i8>))).0), c"CollectControlProjections_Branch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-properties-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 88)).0), get_type_id_node_properties_test(), SuiteApiResolver::<NodePropertiesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-properties-unittest.cc".p(), 88), SuiteApiResolver::<NodePropertiesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-properties-unittest.cc".p(), 88), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodePropertiesTestCollectControlProjectionsBranchTest>(TestFactoryImpl::<NodePropertiesTestCollectControlProjectionsBranchTest>::new_node_properties_test_collect_control_projections_branch_test())).0).release().cast())
    };
}

impl NodePropertiesTestCollectControlProjectionsBranchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodePropertiesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_BRANCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodePropertiesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodePropertiesTestCollectControlProjectionsBranchTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTestCollectControlProjectionsCallTest {
    pub base: NodePropertiesTest,
}

rt::derives!(NodePropertiesTestCollectControlProjectionsCallTest, base: NodePropertiesTest);

impl NodePropertiesTestCollectControlProjectionsCallTest {
    pub unsafe fn test_body(&self) {
        let mut result = rt::room!([Ptr<Node>; 2]);
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let call = self.new_mock_node(MOCK_CALL_OPERATOR.p());
        let if_ex = self.new_mock_node_with_n1_and_n2(common.if_exception(), call, call);
        let if_ok = self.new_mock_node_with_n1(common.if_success(), call);
        NodeProperties::collect_control_projections(call, result.p().cast(), arraysize!(result));
        expect_eq_4!(
            if_ok.p(),
            result[0].p(),
            c"if_ok",
            c"result[0]",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            107
        );
        expect_eq_5!(
            if_ex.p(),
            result[1].p(),
            c"if_ex",
            c"result[1]",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            108
        );
    }
}

pub static NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_node_properties_test_collect_control_projections_call_test_test_info() {
    *NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodePropertiesTest".p(), rt::zeroed!(allocator<i8>))).0), c"CollectControlProjections_Call".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-properties-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 100)).0), get_type_id_node_properties_test(), SuiteApiResolver::<NodePropertiesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-properties-unittest.cc".p(), 100), SuiteApiResolver::<NodePropertiesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-properties-unittest.cc".p(), 100), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodePropertiesTestCollectControlProjectionsCallTest>(TestFactoryImpl::<NodePropertiesTestCollectControlProjectionsCallTest>::new_node_properties_test_collect_control_projections_call_test())).0).release().cast())
    };
}

impl NodePropertiesTestCollectControlProjectionsCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodePropertiesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodePropertiesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodePropertiesTestCollectControlProjectionsCallTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePropertiesTestCollectControlProjectionsSwitchTest {
    pub base: NodePropertiesTest,
}

rt::derives!(NodePropertiesTestCollectControlProjectionsSwitchTest, base: NodePropertiesTest);

impl NodePropertiesTestCollectControlProjectionsSwitchTest {
    pub unsafe fn test_body(&self) {
        let mut result = rt::room!([Ptr<Node>; 3]);
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let sw = self.new_mock_node(common.switch(3));
        let if_default = self.new_mock_node_with_n1(common.if_default(BranchHint::None), sw);
        let if_value1 = self.new_mock_node_with_n1(common.if_value(1, 0, BranchHint::None), sw);
        let if_value2 = self.new_mock_node_with_n1(common.if_value(2, 0, BranchHint::None), sw);
        NodeProperties::collect_control_projections(sw, result.p().cast(), arraysize!(result));
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(any_of::<_, tuple_2<Ptr<Node>, Ptr<Node>>>(if_value1, if_value2)).call_2::<Ptr<Node>, (), (), 0>(c"result[0]".p(), result[0].p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".p(),
                        120,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(any_of::<_, tuple_2<Ptr<Node>, Ptr<Node>>>(if_value1, if_value2)).call_2::<Ptr<Node>, (), (), 0>(c"result[1]".p(), result[1].p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/node-properties-unittest.cc".p(),
                        121,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_5!(
            if_default.p(),
            result[2].p(),
            c"if_default",
            c"result[2]",
            c"../../test/unittests/compiler/node-properties-unittest.cc",
            122
        );
    }
}

pub static NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_SWITCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_node_properties_test_collect_control_projections_switch_test_test_info() {
    *NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_SWITCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodePropertiesTest".p(), rt::zeroed!(allocator<i8>))).0), c"CollectControlProjections_Switch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-properties-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 112)).0), get_type_id_node_properties_test(), SuiteApiResolver::<NodePropertiesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-properties-unittest.cc".p(), 112), SuiteApiResolver::<NodePropertiesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-properties-unittest.cc".p(), 112), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodePropertiesTestCollectControlProjectionsSwitchTest>(TestFactoryImpl::<NodePropertiesTestCollectControlProjectionsSwitchTest>::new_node_properties_test_collect_control_projections_switch_test())).0).release().cast())
    };
}

impl NodePropertiesTestCollectControlProjectionsSwitchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        NodePropertiesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_PROPERTIES_TEST_COLLECT_CONTROL_PROJECTIONS_SWITCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { NodePropertiesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodePropertiesTestCollectControlProjectionsSwitchTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
