// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/diamond-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrDiamondTestBranchHintTest, UniquePtrDiamondTestDiamondChainDiamondTest,
    UniquePtrDiamondTestDiamondChainNTest, UniquePtrDiamondTestDiamondChainNodeTest,
    UniquePtrDiamondTestDiamondNestedFalseTest, UniquePtrDiamondTestDiamondNestedTrueTest,
    UniquePtrDiamondTestDiamondPhisTest, UniquePtrDiamondTestSimpleDiamondTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::v8_fatal;
use crate::src::base::macros::arraysize;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{BranchSemantics, branch_hint_of};
use crate::src::compiler::diamond::Diamond;
use crate::src::compiler::node::Node;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{is_branch, is_if_false, is_if_true, is_merge, is_phi};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_diamond_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
pub struct DiamondTest {
    pub base: GraphTest,
}

rt::derives!(DiamondTest, base: GraphTest);

impl DiamondTest {
    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 5);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DIAMOND_TEST_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestVtable {
    pub destroy: unsafe fn(*mut DiamondTest),
    pub delete: unsafe fn(*mut DiamondTest),
    pub set_up: unsafe fn(*mut DiamondTest),
    pub tear_down: unsafe fn(*mut DiamondTest),
    pub test_body: unsafe fn(*mut DiamondTest),
    pub setup: unsafe fn(*mut DiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_VTABLE: rt::Const<(rt::VTable<DiamondTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DiamondTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestSimpleDiamondTest {
    pub base: DiamondTest,
}

rt::derives!(DiamondTestSimpleDiamondTest, base: DiamondTest);

impl DiamondTestSimpleDiamondTest {
    pub unsafe fn test_body(&self) {
        let p = self.parameter(0);
        let d = Diamond::new(self.graph(), self.common(), p, BranchHint::None, BranchSemantics::Unspecified);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p));
                rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(self.graph().start()));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_branch(t, t_3));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_2)
                );
                t_4.call(gtest_ar.p(), c"d.branch".p(), d.branch.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        28,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d.branch));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"d.if_true".p(), d.if_true.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        29,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d.branch));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"d.if_false".p(), d.if_false.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        30,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d.if_true));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(d.if_false));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_4 = make_predicate_formatter_from_matcher(t_3)
            );
            t_4.call(gtest_ar.p(), c"d.merge".p(), d.merge.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                    31,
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
            Ptr::to(&mut rt::scoped(string::with_value(c"DiamondTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SimpleDiamond".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    25,
                ))
                .0,
            ),
            get_type_id_diamond_test(),
            SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                25,
            ),
            SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                25,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDiamondTestSimpleDiamondTest>(
                    TestFactoryImpl::<DiamondTestSimpleDiamondTest>::new_diamond_test_simple_diamond_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DiamondTestSimpleDiamondTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DiamondTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DIAMOND_TEST_SIMPLE_DIAMOND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DiamondTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestSimpleDiamondTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestSimpleDiamondTest),
    pub delete: unsafe fn(*mut DiamondTestSimpleDiamondTest),
    pub set_up: unsafe fn(*mut DiamondTestSimpleDiamondTest),
    pub tear_down: unsafe fn(*mut DiamondTestSimpleDiamondTest),
    pub test_body: unsafe fn(*mut DiamondTestSimpleDiamondTest),
    pub setup: unsafe fn(*mut DiamondTestSimpleDiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_SIMPLE_DIAMOND_TEST_VTABLE: rt::Const<(rt::VTable<DiamondTestSimpleDiamondTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DiamondTestSimpleDiamondTestVtable {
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
pub struct DiamondTestDiamondChainDiamondTest {
    pub base: DiamondTest,
}

rt::derives!(DiamondTestDiamondChainDiamondTest, base: DiamondTest);

impl DiamondTestDiamondChainDiamondTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let p1 = self.parameter(1);
        let d0 = Diamond::new(self.graph(), self.common(), p0, BranchHint::None, BranchSemantics::Unspecified);
        let d1 = Diamond::new(self.graph(), self.common(), p1, BranchHint::None, BranchSemantics::Unspecified);
        d1.chain(d0.p());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p1));
                rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(d0.merge));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_branch(t, t_3));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_2)
                );
                t_4.call(gtest_ar.p(), c"d1.branch".p(), d1.branch.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        41,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(self.graph().start()));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_branch(t, t_2));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_4 = make_predicate_formatter_from_matcher(t_3)
            );
            t_4.call(gtest_ar.p(), c"d0.branch".p(), d0.branch.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                    42,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DIAMOND_TEST_DIAMOND_CHAIN_DIAMOND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_diamond_test_diamond_chain_diamond_test_test_info() {
    *DIAMOND_TEST_DIAMOND_CHAIN_DIAMOND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DiamondTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DiamondChainDiamond".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    35,
                ))
                .0,
            ),
            get_type_id_diamond_test(),
            SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                35,
            ),
            SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                35,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDiamondTestDiamondChainDiamondTest>(
                    TestFactoryImpl::<DiamondTestDiamondChainDiamondTest>::new_diamond_test_diamond_chain_diamond_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DiamondTestDiamondChainDiamondTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DiamondTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DIAMOND_TEST_DIAMOND_CHAIN_DIAMOND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DiamondTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondChainDiamondTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestDiamondChainDiamondTest),
    pub delete: unsafe fn(*mut DiamondTestDiamondChainDiamondTest),
    pub set_up: unsafe fn(*mut DiamondTestDiamondChainDiamondTest),
    pub tear_down: unsafe fn(*mut DiamondTestDiamondChainDiamondTest),
    pub test_body: unsafe fn(*mut DiamondTestDiamondChainDiamondTest),
    pub setup: unsafe fn(*mut DiamondTestDiamondChainDiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_DIAMOND_CHAIN_DIAMOND_TEST_VTABLE: rt::Const<(
    rt::VTable<DiamondTestDiamondChainDiamondTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DiamondTestDiamondChainDiamondTestVtable {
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
pub struct DiamondTestDiamondChainNodeTest {
    pub base: DiamondTest,
}

rt::derives!(DiamondTestDiamondChainNodeTest, base: DiamondTest);

impl DiamondTestDiamondChainNodeTest {
    pub unsafe fn test_body(&self) {
        let p1 = self.parameter(1);
        let d1 = Diamond::new(self.graph(), self.common(), p1, BranchHint::None, BranchSemantics::Unspecified);
        let other = self.graph().new_node_2(self.common().merge(0));
        d1.chain_node(other);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p1));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(other));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_branch(t, t_3));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_4 = make_predicate_formatter_from_matcher(t_2)
            );
            t_4.call(gtest_ar.p(), c"d1.branch".p(), d1.branch.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                    51,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DIAMOND_TEST_DIAMOND_CHAIN_NODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_diamond_test_diamond_chain_node_test_test_info() {
    *DIAMOND_TEST_DIAMOND_CHAIN_NODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DiamondTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DiamondChainNode".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    46,
                ))
                .0,
            ),
            get_type_id_diamond_test(),
            SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                46,
            ),
            SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                46,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDiamondTestDiamondChainNodeTest>(
                    TestFactoryImpl::<DiamondTestDiamondChainNodeTest>::new_diamond_test_diamond_chain_node_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DiamondTestDiamondChainNodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DiamondTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DIAMOND_TEST_DIAMOND_CHAIN_NODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DiamondTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondChainNodeTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestDiamondChainNodeTest),
    pub delete: unsafe fn(*mut DiamondTestDiamondChainNodeTest),
    pub set_up: unsafe fn(*mut DiamondTestDiamondChainNodeTest),
    pub tear_down: unsafe fn(*mut DiamondTestDiamondChainNodeTest),
    pub test_body: unsafe fn(*mut DiamondTestDiamondChainNodeTest),
    pub setup: unsafe fn(*mut DiamondTestDiamondChainNodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_DIAMOND_CHAIN_NODE_TEST_VTABLE: rt::Const<
    (rt::VTable<DiamondTestDiamondChainNodeTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DiamondTestDiamondChainNodeTestVtable {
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
pub struct DiamondTestDiamondChainNTest {
    pub base: DiamondTest,
}

rt::derives!(DiamondTestDiamondChainNTest, base: DiamondTest);

impl DiamondTestDiamondChainNTest {
    pub unsafe fn test_body(&self) {
        let mut params: [Ptr<Node>; 5] =
            [self.parameter(0), self.parameter(1), self.parameter(2), self.parameter(3), self.parameter(4)];
        let mut d: [Diamond; 5] = [
            Diamond::new(self.graph(), self.common(), params[0], BranchHint::None, BranchSemantics::Unspecified),
            Diamond::new(self.graph(), self.common(), params[1], BranchHint::None, BranchSemantics::Unspecified),
            Diamond::new(self.graph(), self.common(), params[2], BranchHint::None, BranchSemantics::Unspecified),
            Diamond::new(self.graph(), self.common(), params[3], BranchHint::None, BranchSemantics::Unspecified),
            Diamond::new(self.graph(), self.common(), params[4], BranchHint::None, BranchSemantics::Unspecified),
        ];
        for i in 1..5i32 {
            d.p().cast::<Diamond>().offset(i as isize).chain(d.p().cast::<Diamond>().offset((i - 1) as isize));
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    Matcher<Ptr<Node>>,
                    t = <Matcher<Ptr<Node>>>::construct_from_value(*params.p().cast::<Ptr<Node>>().offset(i as isize))
                );
                rt::object!(
                    Matcher<Ptr<Node>>,
                    t_3 = <Matcher<Ptr<Node>>>::construct_from_value(
                        d.p().cast::<Diamond>().offset((i - 1) as isize).merge
                    )
                );
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_branch(t, t_3));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_2)
                );
                t_4.call(gtest_ar.p(), c"d[i].branch".p(), d.p().cast::<Diamond>().offset(i as isize).branch.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        66,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static DIAMOND_TEST_DIAMOND_CHAIN_N_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_diamond_test_diamond_chain_n_test_test_info() {
    *DIAMOND_TEST_DIAMOND_CHAIN_N_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DiamondTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DiamondChainN".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    55,
                ))
                .0,
            ),
            get_type_id_diamond_test(),
            SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                55,
            ),
            SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                55,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDiamondTestDiamondChainNTest>(
                    TestFactoryImpl::<DiamondTestDiamondChainNTest>::new_diamond_test_diamond_chain_n_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DiamondTestDiamondChainNTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DiamondTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DIAMOND_TEST_DIAMOND_CHAIN_N_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DiamondTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondChainNTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestDiamondChainNTest),
    pub delete: unsafe fn(*mut DiamondTestDiamondChainNTest),
    pub set_up: unsafe fn(*mut DiamondTestDiamondChainNTest),
    pub tear_down: unsafe fn(*mut DiamondTestDiamondChainNTest),
    pub test_body: unsafe fn(*mut DiamondTestDiamondChainNTest),
    pub setup: unsafe fn(*mut DiamondTestDiamondChainNTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_DIAMOND_CHAIN_N_TEST_VTABLE: rt::Const<(rt::VTable<DiamondTestDiamondChainNTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DiamondTestDiamondChainNTestVtable {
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
pub struct DiamondTestDiamondNestedTrueTest {
    pub base: DiamondTest,
}

rt::derives!(DiamondTestDiamondNestedTrueTest, base: DiamondTest);

impl DiamondTestDiamondNestedTrueTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let p1 = self.parameter(1);
        let d0 = Diamond::new(self.graph(), self.common(), p0, BranchHint::None, BranchSemantics::Unspecified);
        let d1 = Diamond::new(self.graph(), self.common(), p1, BranchHint::None, BranchSemantics::Unspecified);
        d1.nest(d0.p(), true);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
                rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(self.graph().start()));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_branch(t, t_3));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_2)
                );
                t_4.call(gtest_ar.p(), c"d0.branch".p(), d0.branch.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        79,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d0.branch));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"d0.if_true".p(), d0.if_true.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        80,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d0.branch));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"d0.if_false".p(), d0.if_false.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        81,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d1.merge));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(d0.if_false));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"d0.merge".p(), d0.merge.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        82,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p1));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(d0.if_true));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_branch(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"d1.branch".p(), d1.branch.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        84,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d1.branch));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"d1.if_true".p(), d1.if_true.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        85,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d1.branch));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"d1.if_false".p(), d1.if_false.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        86,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d1.if_true));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(d1.if_false));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_4 = make_predicate_formatter_from_matcher(t_3)
            );
            t_4.call(gtest_ar.p(), c"d1.merge".p(), d1.merge.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                    87,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DIAMOND_TEST_DIAMOND_NESTED_TRUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_diamond_test_diamond_nested_true_test_test_info() {
    *DIAMOND_TEST_DIAMOND_NESTED_TRUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DiamondTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DiamondNested_true".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    71,
                ))
                .0,
            ),
            get_type_id_diamond_test(),
            SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                71,
            ),
            SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                71,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDiamondTestDiamondNestedTrueTest>(
                    TestFactoryImpl::<DiamondTestDiamondNestedTrueTest>::new_diamond_test_diamond_nested_true_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DiamondTestDiamondNestedTrueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DiamondTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DIAMOND_TEST_DIAMOND_NESTED_TRUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DiamondTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondNestedTrueTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestDiamondNestedTrueTest),
    pub delete: unsafe fn(*mut DiamondTestDiamondNestedTrueTest),
    pub set_up: unsafe fn(*mut DiamondTestDiamondNestedTrueTest),
    pub tear_down: unsafe fn(*mut DiamondTestDiamondNestedTrueTest),
    pub test_body: unsafe fn(*mut DiamondTestDiamondNestedTrueTest),
    pub setup: unsafe fn(*mut DiamondTestDiamondNestedTrueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_DIAMOND_NESTED_TRUE_TEST_VTABLE: rt::Const<(
    rt::VTable<DiamondTestDiamondNestedTrueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DiamondTestDiamondNestedTrueTestVtable {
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
pub struct DiamondTestDiamondNestedFalseTest {
    pub base: DiamondTest,
}

rt::derives!(DiamondTestDiamondNestedFalseTest, base: DiamondTest);

impl DiamondTestDiamondNestedFalseTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let p1 = self.parameter(1);
        let d0 = Diamond::new(self.graph(), self.common(), p0, BranchHint::None, BranchSemantics::Unspecified);
        let d1 = Diamond::new(self.graph(), self.common(), p1, BranchHint::None, BranchSemantics::Unspecified);
        d1.nest(d0.p(), false);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
                rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(self.graph().start()));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_branch(t, t_3));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_2)
                );
                t_4.call(gtest_ar.p(), c"d0.branch".p(), d0.branch.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        99,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d0.branch));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"d0.if_true".p(), d0.if_true.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        100,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d0.branch));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"d0.if_false".p(), d0.if_false.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        101,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d0.if_true));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(d1.merge));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"d0.merge".p(), d0.merge.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        102,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p1));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(d0.if_false));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_branch(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"d1.branch".p(), d1.branch.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        104,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d1.branch));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"d1.if_true".p(), d1.if_true.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        105,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d1.branch));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"d1.if_false".p(), d1.if_false.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                        106,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d1.if_true));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(d1.if_false));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_4 = make_predicate_formatter_from_matcher(t_3)
            );
            t_4.call(gtest_ar.p(), c"d1.merge".p(), d1.merge.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                    107,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DIAMOND_TEST_DIAMOND_NESTED_FALSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_diamond_test_diamond_nested_false_test_test_info() {
    *DIAMOND_TEST_DIAMOND_NESTED_FALSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DiamondTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DiamondNested_false".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    91,
                ))
                .0,
            ),
            get_type_id_diamond_test(),
            SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                91,
            ),
            SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                91,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDiamondTestDiamondNestedFalseTest>(
                    TestFactoryImpl::<DiamondTestDiamondNestedFalseTest>::new_diamond_test_diamond_nested_false_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DiamondTestDiamondNestedFalseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DiamondTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DIAMOND_TEST_DIAMOND_NESTED_FALSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DiamondTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondNestedFalseTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestDiamondNestedFalseTest),
    pub delete: unsafe fn(*mut DiamondTestDiamondNestedFalseTest),
    pub set_up: unsafe fn(*mut DiamondTestDiamondNestedFalseTest),
    pub tear_down: unsafe fn(*mut DiamondTestDiamondNestedFalseTest),
    pub test_body: unsafe fn(*mut DiamondTestDiamondNestedFalseTest),
    pub setup: unsafe fn(*mut DiamondTestDiamondNestedFalseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_DIAMOND_NESTED_FALSE_TEST_VTABLE: rt::Const<(
    rt::VTable<DiamondTestDiamondNestedFalseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DiamondTestDiamondNestedFalseTestVtable {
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
pub struct DiamondTestDiamondPhisTest {
    pub base: DiamondTest,
}

rt::derives!(DiamondTestDiamondPhisTest, base: DiamondTest);

impl DiamondTestDiamondPhisTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let p1 = self.parameter(1);
        let p2 = self.parameter(2);
        let d = Diamond::new(self.graph(), self.common(), p0, BranchHint::None, BranchSemantics::Unspecified);
        let mut types: [MachineRepresentation; 2] = [MachineRepresentation::Tagged, MachineRepresentation::Word32];
        let mut i: usize = 0;
        while i < arraysize!(types) {
            {
                let phi = d.phi(*types.p().cast::<MachineRepresentation>().add(i), p1, p2);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
                        rt::object!(
                            Matcher<Ptr<Node>>,
                            t_3 = <Matcher<Ptr<Node>>>::construct_from_value(self.graph().start())
                        );
                        rt::object!(Matcher<Ptr<Node>>, t_2 = is_branch(t, t_3));
                        rt::object!(
                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                            t_4 = make_predicate_formatter_from_matcher(t_2)
                        );
                        t_4.call(gtest_ar.p(), c"d.branch".p(), d.branch.p());
                    }
                    let _gtest_ar = rt::guard(gtest_ar.p());
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                                123,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d.branch));
                        rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                        rt::object!(
                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                            t_3 = make_predicate_formatter_from_matcher(t_2)
                        );
                        t_3.call(gtest_ar.p(), c"d.if_true".p(), d.if_true.p());
                    }
                    let _gtest_ar = rt::guard(gtest_ar.p());
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                                124,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d.branch));
                        rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                        rt::object!(
                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                            t_3 = make_predicate_formatter_from_matcher(t_2)
                        );
                        t_3.call(gtest_ar.p(), c"d.if_false".p(), d.if_false.p());
                    }
                    let _gtest_ar = rt::guard(gtest_ar.p());
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                                125,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(d.if_true));
                        rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(d.if_false));
                        rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                        rt::object!(
                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                            t_4 = make_predicate_formatter_from_matcher(t_3)
                        );
                        t_4.call(gtest_ar.p(), c"d.merge".p(), d.merge.p());
                    }
                    let _gtest_ar = rt::guard(gtest_ar.p());
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                                126,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::object!(
                        Matcher<MachineRepresentation>,
                        t = <Matcher<MachineRepresentation>>::construct_from_value(
                            *types.p().cast::<MachineRepresentation>().add(i)
                        )
                    );
                    rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(p1));
                    rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(p2));
                    rt::object!(Matcher<Ptr<Node>>, t_4 = <Matcher<Ptr<Node>>>::construct_from_value(d.merge));
                    rt::object!(Matcher<Ptr<Node>>, t_5 = is_phi(t, t_2, t_3, t_4));
                    rt::object!(
                        PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                        t_6 = make_predicate_formatter_from_matcher(t_5)
                    );
                    t_6.call(gtest_ar.p(), c"phi".p(), phi.p());
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                            127,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i += 1;
        }
    }
}

pub static DIAMOND_TEST_DIAMOND_PHIS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_diamond_test_diamond_phis_test_test_info() {
    *DIAMOND_TEST_DIAMOND_PHIS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DiamondTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DiamondPhis".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    111,
                ))
                .0,
            ),
            get_type_id_diamond_test(),
            SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                111,
            ),
            SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                111,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDiamondTestDiamondPhisTest>(
                    TestFactoryImpl::<DiamondTestDiamondPhisTest>::new_diamond_test_diamond_phis_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DiamondTestDiamondPhisTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DiamondTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DIAMOND_TEST_DIAMOND_PHIS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DiamondTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondPhisTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestDiamondPhisTest),
    pub delete: unsafe fn(*mut DiamondTestDiamondPhisTest),
    pub set_up: unsafe fn(*mut DiamondTestDiamondPhisTest),
    pub tear_down: unsafe fn(*mut DiamondTestDiamondPhisTest),
    pub test_body: unsafe fn(*mut DiamondTestDiamondPhisTest),
    pub setup: unsafe fn(*mut DiamondTestDiamondPhisTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_DIAMOND_PHIS_TEST_VTABLE: rt::Const<(rt::VTable<DiamondTestDiamondPhisTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DiamondTestDiamondPhisTestVtable {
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
pub struct DiamondTestBranchHintTest {
    pub base: DiamondTest,
}

rt::derives!(DiamondTestBranchHintTest, base: DiamondTest);

impl DiamondTestBranchHintTest {
    pub unsafe fn test_body(&self) {
        let dn = Diamond::new(
            self.graph(),
            self.common(),
            self.parameter(0),
            BranchHint::None,
            BranchSemantics::Unspecified,
        );
        let _cmp = matches!(branch_hint_of(dn.branch.op()), BranchHint::None);
        rt::check!(_cmp, v8_fatal, c"BranchHint::kNone == BranchHintOf(dn.branch->op())");
        let dt = Diamond::new(
            self.graph(),
            self.common(),
            self.parameter(0),
            BranchHint::True,
            BranchSemantics::Unspecified,
        );
        let _cmp = matches!(branch_hint_of(dt.branch.op()), BranchHint::True);
        rt::check!(_cmp, v8_fatal, c"BranchHint::kTrue == BranchHintOf(dt.branch->op())");
        let df = Diamond::new(
            self.graph(),
            self.common(),
            self.parameter(0),
            BranchHint::False,
            BranchSemantics::Unspecified,
        );
        let _cmp = matches!(branch_hint_of(df.branch.op()), BranchHint::False);
        rt::check!(_cmp, v8_fatal, c"BranchHint::kFalse == BranchHintOf(df.branch->op())");
    }
}

pub static DIAMOND_TEST_BRANCH_HINT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_diamond_test_branch_hint_test_test_info() {
    *DIAMOND_TEST_BRANCH_HINT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DiamondTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BranchHint".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    132,
                ))
                .0,
            ),
            get_type_id_diamond_test(),
            SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                132,
            ),
            SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".p(),
                132,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDiamondTestBranchHintTest>(
                    TestFactoryImpl::<DiamondTestBranchHintTest>::new_diamond_test_branch_hint_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DiamondTestBranchHintTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DiamondTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DIAMOND_TEST_BRANCH_HINT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DiamondTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestBranchHintTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestBranchHintTest),
    pub delete: unsafe fn(*mut DiamondTestBranchHintTest),
    pub set_up: unsafe fn(*mut DiamondTestBranchHintTest),
    pub tear_down: unsafe fn(*mut DiamondTestBranchHintTest),
    pub test_body: unsafe fn(*mut DiamondTestBranchHintTest),
    pub setup: unsafe fn(*mut DiamondTestBranchHintTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_BRANCH_HINT_TEST_VTABLE: rt::Const<(rt::VTable<DiamondTestBranchHintTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DiamondTestBranchHintTestVtable {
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
