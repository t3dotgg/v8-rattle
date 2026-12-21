// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/graph-trimmer-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrGraphTrimmerTestDeadAndLiveUsesOfStartTest, UniquePtrGraphTrimmerTestDeadUseOfStartTest,
    UniquePtrGraphTrimmerTestEmptyTest, UniquePtrGraphTrimmerTestRootsTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::tuple::tuple_1;
use crate::src::base::flags::Flags;
use crate::src::base::macros::arraysize;
use crate::src::compiler::graph_trimmer::GraphTrimmer;
use crate::src::compiler::node::{Node, NodeInputs, NodeUses};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are_ptrrtcvoid, unordered_elements_are_with_2_matchers,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_graph_trimmer_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are_with_matcher, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_4, expect_eq_5,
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
pub struct GraphTrimmerTest {
    pub base: GraphTest,
}

rt::derives!(GraphTrimmerTest, base: GraphTest);

impl GraphTrimmerTest {
    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_TRIMMER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn trim_graph_with_root(&self, root: Ptr<Node>) {
        let roots: [Ptr<Node>; 1] = [root];
        rt::object!(trimmer = GraphTrimmer::construct(self.zone(), self.graph()));
        trimmer.trim_graph_with_begin(roots[0].p(), roots.p().cast::<Ptr<Node>>().add(arraysize!(roots)));
    }

    #[inline]
    pub unsafe fn trim_graph(&self) {
        rt::object!(trimmer = GraphTrimmer::construct(self.zone(), self.graph()));
        trimmer.trim_graph();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTestVtable {
    pub destroy: unsafe fn(*mut GraphTrimmerTest),
    pub delete: unsafe fn(*mut GraphTrimmerTest),
    pub set_up: unsafe fn(*mut GraphTrimmerTest),
    pub tear_down: unsafe fn(*mut GraphTrimmerTest),
    pub test_body: unsafe fn(*mut GraphTrimmerTest),
    pub setup: unsafe fn(*mut GraphTrimmerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_TRIMMER_TEST_VTABLE: rt::Const<(rt::VTable<GraphTrimmerTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GraphTrimmerTestVtable {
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

pub static DEAD0: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_dead0() {
    DEAD0.start().construct(
        IrOpcodeValue::Dead as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Dead0".p(),
        0,
        0,
        1,
        0,
        0,
        0,
    );
}

pub static LIVE0: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_live0() {
    LIVE0.start().construct(
        IrOpcodeValue::Dead as u16,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Live0".p(),
        0,
        0,
        1,
        0,
        0,
        1,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTestEmptyTest {
    pub base: GraphTrimmerTest,
}

rt::derives!(GraphTrimmerTestEmptyTest, base: GraphTrimmerTest);

impl GraphTrimmerTestEmptyTest {
    pub unsafe fn test_body(&self) {
        let start = self.graph().new_node_2(self.common().start(0));
        let end = self.graph().new_node_with_node(self.common().end(1), start);
        self.graph().set_start(start);
        self.graph().set_end(end);
        self.trim_graph();
        expect_eq_4!(
            end.p(),
            Ptr::to(&mut self.graph().end()),
            c"end",
            c"graph()->end()",
            c"../../test/unittests/compiler/graph-trimmer-unittest.cc",
            49
        );
        expect_eq_4!(
            start.p(),
            Ptr::to(&mut self.graph().start()),
            c"start",
            c"graph()->start()",
            c"../../test/unittests/compiler/graph-trimmer-unittest.cc",
            50
        );
        expect_eq_5!(
            start.p(),
            Ptr::to(&mut end.input_at(0)),
            c"start",
            c"end->InputAt(0)",
            c"../../test/unittests/compiler/graph-trimmer-unittest.cc",
            51
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GraphTrimmerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    43,
                ))
                .0,
            ),
            get_type_id_graph_trimmer_test(),
            SuiteApiResolver::<GraphTrimmerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(),
                43,
            ),
            SuiteApiResolver::<GraphTrimmerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(),
                43,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGraphTrimmerTestEmptyTest>(
                    TestFactoryImpl::<GraphTrimmerTestEmptyTest>::new_graph_trimmer_test_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GraphTrimmerTestEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphTrimmerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_TRIMMER_TEST_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTrimmerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut GraphTrimmerTestEmptyTest),
    pub delete: unsafe fn(*mut GraphTrimmerTestEmptyTest),
    pub set_up: unsafe fn(*mut GraphTrimmerTestEmptyTest),
    pub tear_down: unsafe fn(*mut GraphTrimmerTestEmptyTest),
    pub test_body: unsafe fn(*mut GraphTrimmerTestEmptyTest),
    pub setup: unsafe fn(*mut GraphTrimmerTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_TRIMMER_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<GraphTrimmerTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GraphTrimmerTestEmptyTestVtable {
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
pub struct GraphTrimmerTestDeadUseOfStartTest {
    pub base: GraphTrimmerTest,
}

rt::derives!(GraphTrimmerTestDeadUseOfStartTest, base: GraphTrimmerTest);

impl GraphTrimmerTestDeadUseOfStartTest {
    pub unsafe fn test_body(&self) {
        let dead0 = self.graph().new_node_with_node(DEAD0.p(), self.graph().start());
        self.graph().set_end(self.graph().new_node_with_node(self.common().end(1), self.graph().start()));
        self.trim_graph();
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_ptrrtcvoid(Ptr::to(&mut Ptr::null()))).call_2::<NodeInputs, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"dead0->inputs()".p(), Ptr::to(&mut dead0.inputs())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(),
                        59,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(self.graph().end())).call_2::<NodeUses, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"graph()->start()->uses()".p(), Ptr::to(&mut self.graph().start().uses())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(),
                    60,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GRAPH_TRIMMER_TEST_DEAD_USE_OF_START_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_trimmer_test_dead_use_of_start_test_test_info() {
    *GRAPH_TRIMMER_TEST_DEAD_USE_OF_START_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GraphTrimmerTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeadUseOfStart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 55)).0), get_type_id_graph_trimmer_test(), SuiteApiResolver::<GraphTrimmerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(), 55), SuiteApiResolver::<GraphTrimmerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(), 55), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGraphTrimmerTestDeadUseOfStartTest>(TestFactoryImpl::<GraphTrimmerTestDeadUseOfStartTest>::new_graph_trimmer_test_dead_use_of_start_test())).0).release().cast())
    };
}

impl GraphTrimmerTestDeadUseOfStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphTrimmerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_TRIMMER_TEST_DEAD_USE_OF_START_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTrimmerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTestDeadUseOfStartTestVtable {
    pub destroy: unsafe fn(*mut GraphTrimmerTestDeadUseOfStartTest),
    pub delete: unsafe fn(*mut GraphTrimmerTestDeadUseOfStartTest),
    pub set_up: unsafe fn(*mut GraphTrimmerTestDeadUseOfStartTest),
    pub tear_down: unsafe fn(*mut GraphTrimmerTestDeadUseOfStartTest),
    pub test_body: unsafe fn(*mut GraphTrimmerTestDeadUseOfStartTest),
    pub setup: unsafe fn(*mut GraphTrimmerTestDeadUseOfStartTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_TRIMMER_TEST_DEAD_USE_OF_START_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphTrimmerTestDeadUseOfStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GraphTrimmerTestDeadUseOfStartTestVtable {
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
pub struct GraphTrimmerTestDeadAndLiveUsesOfStartTest {
    pub base: GraphTrimmerTest,
}

rt::derives!(GraphTrimmerTestDeadAndLiveUsesOfStartTest, base: GraphTrimmerTest);

impl GraphTrimmerTestDeadAndLiveUsesOfStartTest {
    pub unsafe fn test_body(&self) {
        let dead0 = self.graph().new_node_with_node(DEAD0.p(), self.graph().start());
        let live0 = self.graph().new_node_with_node(LIVE0.p(), self.graph().start());
        self.graph().set_end(self.graph().new_node_with_node(self.common().end(1), live0));
        self.trim_graph();
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_ptrrtcvoid(Ptr::to(&mut Ptr::null()))).call_2::<NodeInputs, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"dead0->inputs()".p(), Ptr::to(&mut dead0.inputs())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(),
                        69,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(live0)).call_2::<NodeUses, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"graph()->start()->uses()".p(), Ptr::to(&mut self.graph().start().uses())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(),
                        70,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1<Ptr<Node>>>(self.graph().end())).call_2::<NodeUses, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, 0>(c"live0->uses()".p(), Ptr::to(&mut live0.uses())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(),
                    71,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GRAPH_TRIMMER_TEST_DEAD_AND_LIVE_USES_OF_START_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_trimmer_test_dead_and_live_uses_of_start_test_test_info() {
    *GRAPH_TRIMMER_TEST_DEAD_AND_LIVE_USES_OF_START_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GraphTrimmerTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeadAndLiveUsesOfStart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 64)).0), get_type_id_graph_trimmer_test(), SuiteApiResolver::<GraphTrimmerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(), 64), SuiteApiResolver::<GraphTrimmerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(), 64), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGraphTrimmerTestDeadAndLiveUsesOfStartTest>(TestFactoryImpl::<GraphTrimmerTestDeadAndLiveUsesOfStartTest>::new_graph_trimmer_test_dead_and_live_uses_of_start_test())).0).release().cast())
    };
}

impl GraphTrimmerTestDeadAndLiveUsesOfStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphTrimmerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GRAPH_TRIMMER_TEST_DEAD_AND_LIVE_USES_OF_START_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTrimmerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTestDeadAndLiveUsesOfStartTestVtable {
    pub destroy: unsafe fn(*mut GraphTrimmerTestDeadAndLiveUsesOfStartTest),
    pub delete: unsafe fn(*mut GraphTrimmerTestDeadAndLiveUsesOfStartTest),
    pub set_up: unsafe fn(*mut GraphTrimmerTestDeadAndLiveUsesOfStartTest),
    pub tear_down: unsafe fn(*mut GraphTrimmerTestDeadAndLiveUsesOfStartTest),
    pub test_body: unsafe fn(*mut GraphTrimmerTestDeadAndLiveUsesOfStartTest),
    pub setup: unsafe fn(*mut GraphTrimmerTestDeadAndLiveUsesOfStartTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_TRIMMER_TEST_DEAD_AND_LIVE_USES_OF_START_TEST_VTABLE: rt::Const<(
    rt::VTable<GraphTrimmerTestDeadAndLiveUsesOfStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GraphTrimmerTestDeadAndLiveUsesOfStartTestVtable {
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
pub struct GraphTrimmerTestRootsTest {
    pub base: GraphTrimmerTest,
}

rt::derives!(GraphTrimmerTestRootsTest, base: GraphTrimmerTest);

impl GraphTrimmerTestRootsTest {
    pub unsafe fn test_body(&self) {
        let live0 = self.graph().new_node_with_node(LIVE0.p(), self.graph().start());
        let live1 = self.graph().new_node_with_node(LIVE0.p(), self.graph().start());
        self.graph().set_end(self.graph().new_node_with_node(self.common().end(1), live0));
        self.trim_graph_with_root(live1);
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(unordered_elements_are_with_2_matchers(live0, live1)).call_2::<NodeUses, (), (), 2>(c"graph()->start()->uses()".p(), Ptr::to(&mut self.graph().start().uses())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(),
                    80,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GRAPH_TRIMMER_TEST_ROOTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_graph_trimmer_test_roots_test_test_info() {
    *GRAPH_TRIMMER_TEST_ROOTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"GraphTrimmerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Roots".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    75,
                ))
                .0,
            ),
            get_type_id_graph_trimmer_test(),
            SuiteApiResolver::<GraphTrimmerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(),
                75,
            ),
            SuiteApiResolver::<GraphTrimmerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/graph-trimmer-unittest.cc".p(),
                75,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrGraphTrimmerTestRootsTest>(
                    TestFactoryImpl::<GraphTrimmerTestRootsTest>::new_graph_trimmer_test_roots_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl GraphTrimmerTestRootsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphTrimmerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GRAPH_TRIMMER_TEST_ROOTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTrimmerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphTrimmerTestRootsTestVtable {
    pub destroy: unsafe fn(*mut GraphTrimmerTestRootsTest),
    pub delete: unsafe fn(*mut GraphTrimmerTestRootsTest),
    pub set_up: unsafe fn(*mut GraphTrimmerTestRootsTest),
    pub tear_down: unsafe fn(*mut GraphTrimmerTestRootsTest),
    pub test_body: unsafe fn(*mut GraphTrimmerTestRootsTest),
    pub setup: unsafe fn(*mut GraphTrimmerTestRootsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GRAPH_TRIMMER_TEST_ROOTS_TEST_VTABLE: rt::Const<(rt::VTable<GraphTrimmerTestRootsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GraphTrimmerTestRootsTestVtable {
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
