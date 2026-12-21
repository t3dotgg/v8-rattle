// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/common-operator-reducer-unittest.cc

use std::ptr;
use crate::lib::functional::{__policy_storage, function, function_5};
use crate::lib::memory::{
    UniquePtrCommonOperatorReducerTestBranchWithBooleanNotTest,
    UniquePtrCommonOperatorReducerTestBranchWithFalseConstantTest,
    UniquePtrCommonOperatorReducerTestBranchWithInt32OneConstantTest,
    UniquePtrCommonOperatorReducerTestBranchWithInt32ZeroConstantTest,
    UniquePtrCommonOperatorReducerTestBranchWithSelectTest,
    UniquePtrCommonOperatorReducerTestBranchWithTrueConstantTest,
    UniquePtrCommonOperatorReducerTestEffectPhiWithLoopTest, UniquePtrCommonOperatorReducerTestEffectPhiWithMergeTest,
    UniquePtrCommonOperatorReducerTestMergeOfUnusedDiamond0Test,
    UniquePtrCommonOperatorReducerTestMergeOfUnusedDiamond1Test,
    UniquePtrCommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest,
    UniquePtrCommonOperatorReducerTestPhiToFloat32AbsTest, UniquePtrCommonOperatorReducerTestPhiToFloat64AbsTest,
    UniquePtrCommonOperatorReducerTestPhiWithLoopTest, UniquePtrCommonOperatorReducerTestPhiWithMergeTest,
    UniquePtrCommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest,
    UniquePtrCommonOperatorReducerTestSelectToFloat32AbsTest, UniquePtrCommonOperatorReducerTestSelectToFloat64AbsTest,
    UniquePtrCommonOperatorReducerTestSelectWithFalseConstantTest,
    UniquePtrCommonOperatorReducerTestSelectWithInt32OneConstantTest,
    UniquePtrCommonOperatorReducerTestSelectWithInt32ZeroConstantTest,
    UniquePtrCommonOperatorReducerTestSelectWithSameThenAndElseTest,
    UniquePtrCommonOperatorReducerTestSelectWithTrueConstantTest,
    UniquePtrCommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest,
    UniquePtrCommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest,
    UniquePtrCommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::tuple::{TupleMatcher, tuple_1, tuple_2};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{BranchSemantics, branch_hint_of, negate_branch_hint};
use crate::src::compiler::common_operator_reducer::CommonOperatorReducer;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, Reduction};
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder, MachineOperatorBuilderFlag};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::simplified_operator::SimplifiedOperatorBuilder;
use crate::test_::unittests::compiler::graph_reducer_unittest::MockAdvancedReducerEditor;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    is_branch, is_dead, is_end_with_control1_matcher_and_control2_matcher, is_float32_abs, is_float64_abs, is_if_false,
    is_if_true, is_return,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_common_operator_reducer_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, expect_that_4,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    MockSpec, MockSpec_3, expect_call,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, assert_true_2, expect_eq_2,
    expect_eq_4, expect_eq_5,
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
pub struct CommonOperatorReducerTest {
    pub base: GraphTest,
    pub machine: MachineOperatorBuilder,
    pub simplified: SimplifiedOperatorBuilder,
}

rt::derives!(CommonOperatorReducerTest, base: GraphTest);

impl CommonOperatorReducerTest {
    #[inline]
    pub unsafe fn construct(&self, num_parameters: i32) {
        GraphTest::construct(self, num_parameters);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_VTABLE));
        self.machine.construct(
            self.zone(),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
        self.simplified.construct(self.zone());
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }

    #[inline]
    pub unsafe fn reduce_advanced_reducer_editor(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        node: Ptr<Node>,
        branch_semantics: BranchSemantics,
        flags: EnumSet<MachineOperatorBuilderFlag, usize>,
    ) -> Reduction {
        rt::local!(
            machine = MachineOperatorBuilder::construct(
                self.zone(),
                MachineType::PointerRepresentation(),
                flags,
                AlignmentRequirements::full_unaligned_access_support()
            )
        );
        rt::local!(
            reducer = CommonOperatorReducer::construct(
                editor,
                self.graph(),
                self.broker(),
                self.common(),
                machine,
                self.zone(),
                branch_semantics
            )
        );
        reducer.reduce(node)
    }

    #[inline]
    pub unsafe fn reduce(
        &self,
        node: Ptr<Node>,
        branch_semantics: BranchSemantics,
        flags: EnumSet<MachineOperatorBuilderFlag, usize>,
    ) -> Reduction {
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        self.reduce_advanced_reducer_editor(editor.cast(), node, branch_semantics, flags)
    }

    #[inline]
    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.machine.p() }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.simplified.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_VTABLE: rt::Const<(rt::VTable<CommonOperatorReducerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CommonOperatorReducerTestVtable {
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

pub static BRANCH_HINTS: rt::Const<[BranchHint; 3]> =
    rt::Const::new([BranchHint::None, BranchHint::False, BranchHint::True]);

pub static MACHINE_REPRESENTATIONS: rt::Const<[MachineRepresentation; 8]> = rt::Const::new([
    MachineRepresentation::Bit,
    MachineRepresentation::Word8,
    MachineRepresentation::Word16,
    MachineRepresentation::Word32,
    MachineRepresentation::Word64,
    MachineRepresentation::Float32,
    MachineRepresentation::Float64,
    MachineRepresentation::Tagged,
]);

pub static OP0: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_op0() {
    OP0.start().construct(
        0,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Op0".p(),
        0,
        0,
        0,
        1,
        1,
        0,
    );
}

// -----------------------------------------------------------------------------
// Branch

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithInt32ZeroConstantTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestBranchWithInt32ZeroConstantTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestBranchWithInt32ZeroConstantTest {
    pub unsafe fn test_body(&self) {
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                        79,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(hint),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !hint_done {
                    {
                        let control = self.graph().start();
                        let branch = self.graph().new_node_with_2_nodes(
                            self.common().branch(hint, BranchSemantics::Unspecified),
                            self.int32_constant(0),
                            control,
                        );
                        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
                        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
                        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
                        {
                            rt::temp!(t, Matcher<Ptr<Node>>);
                            t.p().construct_from_value(if_true);
                            let a = t.live();
                            rt::temp!(t_3, Matcher<Ptr<Node>>);
                            is_dead(t_3.p());
                            rt::temp!(t_2, MockSpec_3);
                            editor.gmock_replace(t_2.p(), a, t_3.live());
                            t_2.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 86, c"editor".p(), c"Replace(if_true, IsDead())".p());
                        }
                        {
                            rt::temp!(t, Matcher<Ptr<Node>>);
                            t.p().construct_from_value(if_false);
                            let a = t.live();
                            rt::temp!(t_2, Matcher<Ptr<Node>>);
                            t_2.p().construct_from_value(control);
                            rt::temp!(t_3, MockSpec_3);
                            editor.gmock_replace(t_3.p(), a, t_2.live());
                            t_3.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 87, c"editor".p(), c"Replace(if_false, control)".p());
                        }
                        let r = self.reduce_advanced_reducer_editor(
                            editor.cast(),
                            branch,
                            BranchSemantics::Machine,
                            MachineOperatorBuilder::NO_FLAGS,
                        );
                        assert_true!(
                            r.changed(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                            c"r.Changed()",
                            89
                        );
                        expect_that_4!(
                            Ptr::to(&mut r.replacement()),
                            c"r.replacement()",
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                            90
                        );
                    }
                    hint_done = true;
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BranchWithInt32ZeroConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 78)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 78), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 78), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestBranchWithInt32ZeroConstantTest>(TestFactoryImpl::<CommonOperatorReducerTestBranchWithInt32ZeroConstantTest>::new_common_operator_reducer_test_branch_with_int32_zero_constant_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestBranchWithInt32ZeroConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_INT32_ZERO_CONSTANT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Branch
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithInt32ZeroConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32ZeroConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32ZeroConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32ZeroConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32ZeroConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32ZeroConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32ZeroConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_INT32_ZERO_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestBranchWithInt32ZeroConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestBranchWithInt32ZeroConstantTestVtable {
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
pub struct CommonOperatorReducerTestBranchWithInt32OneConstantTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestBranchWithInt32OneConstantTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestBranchWithInt32OneConstantTest {
    pub unsafe fn test_body(&self) {
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                        96,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(hint),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !hint_done {
                    {
                        let control = self.graph().start();
                        let branch = self.graph().new_node_with_2_nodes(
                            self.common().branch(hint, BranchSemantics::Unspecified),
                            self.int32_constant(1),
                            control,
                        );
                        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
                        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
                        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
                        {
                            rt::temp!(t, Matcher<Ptr<Node>>);
                            t.p().construct_from_value(if_true);
                            let a = t.live();
                            rt::temp!(t_3, Matcher<Ptr<Node>>);
                            t_3.p().construct_from_value(control);
                            rt::temp!(t_2, MockSpec_3);
                            editor.gmock_replace(t_2.p(), a, t_3.live());
                            t_2.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 103, c"editor".p(), c"Replace(if_true, control)".p());
                        }
                        {
                            rt::temp!(t, Matcher<Ptr<Node>>);
                            t.p().construct_from_value(if_false);
                            let a = t.live();
                            rt::temp!(t_2, Matcher<Ptr<Node>>);
                            is_dead(t_2.p());
                            rt::temp!(t_3, MockSpec_3);
                            editor.gmock_replace(t_3.p(), a, t_2.live());
                            t_3.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 104, c"editor".p(), c"Replace(if_false, IsDead())".p());
                        }
                        let r = self.reduce_advanced_reducer_editor(
                            editor.cast(),
                            branch,
                            BranchSemantics::Machine,
                            MachineOperatorBuilder::NO_FLAGS,
                        );
                        assert_true!(
                            r.changed(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                            c"r.Changed()",
                            106
                        );
                        expect_that_4!(
                            Ptr::to(&mut r.replacement()),
                            c"r.replacement()",
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                            107
                        );
                    }
                    hint_done = true;
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_INT32_ONE_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_branch_with_int32_one_constant_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_INT32_ONE_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BranchWithInt32OneConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 95)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 95), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 95), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestBranchWithInt32OneConstantTest>(TestFactoryImpl::<CommonOperatorReducerTestBranchWithInt32OneConstantTest>::new_common_operator_reducer_test_branch_with_int32_one_constant_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestBranchWithInt32OneConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_INT32_ONE_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithInt32OneConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32OneConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32OneConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32OneConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32OneConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32OneConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestBranchWithInt32OneConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_INT32_ONE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestBranchWithInt32OneConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestBranchWithInt32OneConstantTestVtable {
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
pub struct CommonOperatorReducerTestBranchWithFalseConstantTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestBranchWithFalseConstantTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestBranchWithFalseConstantTest {
    pub unsafe fn test_body(&self) {
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                        113,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(hint),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !hint_done {
                    {
                        let control = self.graph().start();
                        let branch = self.graph().new_node_with_2_nodes(
                            self.common().branch(hint, BranchSemantics::Unspecified),
                            self.false_constant(),
                            control,
                        );
                        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
                        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
                        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
                        {
                            rt::temp!(t, Matcher<Ptr<Node>>);
                            t.p().construct_from_value(if_true);
                            let a = t.live();
                            rt::temp!(t_3, Matcher<Ptr<Node>>);
                            is_dead(t_3.p());
                            rt::temp!(t_2, MockSpec_3);
                            editor.gmock_replace(t_2.p(), a, t_3.live());
                            t_2.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 120, c"editor".p(), c"Replace(if_true, IsDead())".p());
                        }
                        {
                            rt::temp!(t, Matcher<Ptr<Node>>);
                            t.p().construct_from_value(if_false);
                            let a = t.live();
                            rt::temp!(t_2, Matcher<Ptr<Node>>);
                            t_2.p().construct_from_value(control);
                            rt::temp!(t_3, MockSpec_3);
                            editor.gmock_replace(t_3.p(), a, t_2.live());
                            t_3.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 121, c"editor".p(), c"Replace(if_false, control)".p());
                        }
                        let r = self.reduce_advanced_reducer_editor(
                            editor.cast(),
                            branch,
                            BranchSemantics::JS,
                            MachineOperatorBuilder::NO_FLAGS,
                        );
                        assert_true!(
                            r.changed(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                            c"r.Changed()",
                            123
                        );
                        expect_that_4!(
                            Ptr::to(&mut r.replacement()),
                            c"r.replacement()",
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                            124
                        );
                    }
                    hint_done = true;
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_FALSE_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_branch_with_false_constant_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_FALSE_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BranchWithFalseConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 112)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 112), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 112), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestBranchWithFalseConstantTest>(TestFactoryImpl::<CommonOperatorReducerTestBranchWithFalseConstantTest>::new_common_operator_reducer_test_branch_with_false_constant_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestBranchWithFalseConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_FALSE_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithFalseConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestBranchWithFalseConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestBranchWithFalseConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestBranchWithFalseConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestBranchWithFalseConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestBranchWithFalseConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestBranchWithFalseConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_FALSE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestBranchWithFalseConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestBranchWithFalseConstantTestVtable {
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
pub struct CommonOperatorReducerTestBranchWithTrueConstantTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestBranchWithTrueConstantTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestBranchWithTrueConstantTest {
    pub unsafe fn test_body(&self) {
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                        130,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(hint),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !hint_done {
                    {
                        let control = self.graph().start();
                        let branch = self.graph().new_node_with_2_nodes(
                            self.common().branch(hint, BranchSemantics::Unspecified),
                            self.true_constant(),
                            control,
                        );
                        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
                        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
                        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
                        {
                            rt::temp!(t, Matcher<Ptr<Node>>);
                            t.p().construct_from_value(if_true);
                            let a = t.live();
                            rt::temp!(t_3, Matcher<Ptr<Node>>);
                            t_3.p().construct_from_value(control);
                            rt::temp!(t_2, MockSpec_3);
                            editor.gmock_replace(t_2.p(), a, t_3.live());
                            t_2.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 137, c"editor".p(), c"Replace(if_true, control)".p());
                        }
                        {
                            rt::temp!(t, Matcher<Ptr<Node>>);
                            t.p().construct_from_value(if_false);
                            let a = t.live();
                            rt::temp!(t_2, Matcher<Ptr<Node>>);
                            is_dead(t_2.p());
                            rt::temp!(t_3, MockSpec_3);
                            editor.gmock_replace(t_3.p(), a, t_2.live());
                            t_3.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 138, c"editor".p(), c"Replace(if_false, IsDead())".p());
                        }
                        let r = self.reduce_advanced_reducer_editor(
                            editor.cast(),
                            branch,
                            BranchSemantics::JS,
                            MachineOperatorBuilder::NO_FLAGS,
                        );
                        assert_true!(
                            r.changed(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                            c"r.Changed()",
                            140
                        );
                        expect_that_4!(
                            Ptr::to(&mut r.replacement()),
                            c"r.replacement()",
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                            141
                        );
                    }
                    hint_done = true;
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_TRUE_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_branch_with_true_constant_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_TRUE_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BranchWithTrueConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 129)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 129), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 129), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestBranchWithTrueConstantTest>(TestFactoryImpl::<CommonOperatorReducerTestBranchWithTrueConstantTest>::new_common_operator_reducer_test_branch_with_true_constant_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestBranchWithTrueConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_TRUE_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithTrueConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestBranchWithTrueConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestBranchWithTrueConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestBranchWithTrueConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestBranchWithTrueConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestBranchWithTrueConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestBranchWithTrueConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_TRUE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestBranchWithTrueConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestBranchWithTrueConstantTestVtable {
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
pub struct CommonOperatorReducerTestBranchWithBooleanNotTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestBranchWithBooleanNotTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestBranchWithBooleanNotTest {
    pub unsafe fn test_body(&self) {
        let value = self.parameter(0);
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                        148,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(hint),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !hint_done {
                    {
                        let control = self.graph().start();
                        let branch = self.graph().new_node_with_2_nodes(
                            self.common().branch(hint, BranchSemantics::Unspecified),
                            self.graph().new_node_with_node(self.simplified().boolean_not(), value),
                            control,
                        );
                        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
                        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
                        let r = self.reduce(branch, BranchSemantics::JS, MachineOperatorBuilder::NO_FLAGS);
                        assert_true!(
                            r.changed(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                            c"r.Changed()",
                            156
                        );
                        expect_eq_4!(
                            branch.p(),
                            Ptr::to(&mut r.replacement()),
                            c"branch",
                            c"r.replacement()",
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                            157
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(value));
                                rt::object!(
                                    Matcher<Ptr<Node>>,
                                    t_2 = <Matcher<Ptr<Node>>>::construct_from_value(control)
                                );
                                rt::object!(Matcher<Ptr<Node>>, t_3 = is_branch(t, t_2));
                                rt::object!(
                                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                    t_4 = make_predicate_formatter_from_matcher(t_3)
                                );
                                t_4.call(gtest_ar.p(), c"branch".p(), branch.p());
                            }
                            let _gtest_ar = rt::guard(gtest_ar.p());
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                                        158,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(branch));
                                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                                rt::object!(
                                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                    t_3 = make_predicate_formatter_from_matcher(t_2)
                                );
                                t_3.call(gtest_ar.p(), c"if_false".p(), if_false.p());
                            }
                            let _gtest_ar = rt::guard(gtest_ar.p());
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                                        159,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(branch));
                                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                                rt::object!(
                                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                    t_3 = make_predicate_formatter_from_matcher(t_2)
                                );
                                t_3.call(gtest_ar.p(), c"if_true".p(), if_true.p());
                            }
                            let _gtest_ar = rt::guard(gtest_ar.p());
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                                        160,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        expect_eq_2!(
                            Ptr::to(&mut negate_branch_hint(hint)),
                            Ptr::to(&mut branch_hint_of(branch.op())),
                            BranchHint,
                            BranchHint,
                            c"NegateBranchHint(hint)",
                            c"BranchHintOf(branch->op())",
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                            161
                        );
                    }
                    hint_done = true;
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_BOOLEAN_NOT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_branch_with_boolean_not_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_BOOLEAN_NOT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BranchWithBooleanNot".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 146)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 146), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 146), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestBranchWithBooleanNotTest>(TestFactoryImpl::<CommonOperatorReducerTestBranchWithBooleanNotTest>::new_common_operator_reducer_test_branch_with_boolean_not_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestBranchWithBooleanNotTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_BOOLEAN_NOT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithBooleanNotTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestBranchWithBooleanNotTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestBranchWithBooleanNotTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestBranchWithBooleanNotTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestBranchWithBooleanNotTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestBranchWithBooleanNotTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestBranchWithBooleanNotTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_BOOLEAN_NOT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestBranchWithBooleanNotTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestBranchWithBooleanNotTestVtable {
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
pub struct CommonOperatorReducerTestBranchWithSelectTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestBranchWithSelectTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestBranchWithSelectTest {
    pub unsafe fn test_body(&self) {
        let value = self.parameter(0);
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                        167,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(hint),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !hint_done {
                    {
                        let control = self.graph().start();
                        let branch = self.graph().new_node_with_2_nodes(
                            self.common().branch(hint, BranchSemantics::Unspecified),
                            self.graph().new_node_with_3_nodes(
                                self.common().select(
                                    MachineRepresentation::Tagged,
                                    BranchHint::None,
                                    BranchSemantics::Unspecified,
                                ),
                                value,
                                self.false_constant(),
                                self.true_constant(),
                            ),
                            control,
                        );
                        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
                        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
                        let r = self.reduce(branch, BranchSemantics::JS, MachineOperatorBuilder::NO_FLAGS);
                        assert_true!(
                            r.changed(),
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                            c"r.Changed()",
                            177
                        );
                        expect_eq_4!(
                            branch.p(),
                            Ptr::to(&mut r.replacement()),
                            c"branch",
                            c"r.replacement()",
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                            178
                        );
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(value));
                                rt::object!(
                                    Matcher<Ptr<Node>>,
                                    t_2 = <Matcher<Ptr<Node>>>::construct_from_value(control)
                                );
                                rt::object!(Matcher<Ptr<Node>>, t_3 = is_branch(t, t_2));
                                rt::object!(
                                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                    t_4 = make_predicate_formatter_from_matcher(t_3)
                                );
                                t_4.call(gtest_ar.p(), c"branch".p(), branch.p());
                            }
                            let _gtest_ar = rt::guard(gtest_ar.p());
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                                        179,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(branch));
                                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                                rt::object!(
                                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                    t_3 = make_predicate_formatter_from_matcher(t_2)
                                );
                                t_3.call(gtest_ar.p(), c"if_false".p(), if_false.p());
                            }
                            let _gtest_ar = rt::guard(gtest_ar.p());
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                                        180,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        {
                            let mut gtest_ar = rt::room!(AssertionResult);
                            {
                                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(branch));
                                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                                rt::object!(
                                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                    t_3 = make_predicate_formatter_from_matcher(t_2)
                                );
                                t_3.call(gtest_ar.p(), c"if_true".p(), if_true.p());
                            }
                            let _gtest_ar = rt::guard(gtest_ar.p());
                            if !gtest_ar.to_bool() {
                                rt::object!(t = Message::construct());
                                rt::object!(
                                    t_2 = AssertHelper::construct(
                                        TestPartResultType::NonFatalFailure,
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                                        181,
                                        gtest_ar.failure_message()
                                    )
                                );
                                t_2.assign(t);
                            }
                        }
                        expect_eq_2!(
                            Ptr::to(&mut negate_branch_hint(hint)),
                            Ptr::to(&mut branch_hint_of(branch.op())),
                            BranchHint,
                            BranchHint,
                            c"NegateBranchHint(hint)",
                            c"BranchHintOf(branch->op())",
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                            182
                        );
                    }
                    hint_done = true;
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_SELECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_branch_with_select_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_SELECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BranchWithSelect".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 165)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 165), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 165), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestBranchWithSelectTest>(TestFactoryImpl::<CommonOperatorReducerTestBranchWithSelectTest>::new_common_operator_reducer_test_branch_with_select_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestBranchWithSelectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_SELECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestBranchWithSelectTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestBranchWithSelectTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestBranchWithSelectTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestBranchWithSelectTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestBranchWithSelectTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestBranchWithSelectTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestBranchWithSelectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_BRANCH_WITH_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestBranchWithSelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestBranchWithSelectTestVtable {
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

// -----------------------------------------------------------------------------
// Merge

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestMergeOfUnusedDiamond0Test {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestMergeOfUnusedDiamond0Test, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestMergeOfUnusedDiamond0Test {
    pub unsafe fn test_body(&self) {
        let value = self.parameter(0);
        let control = self.graph().start();
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            value,
            control,
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let r = self.reduce(
            self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false),
            BranchSemantics::JS,
            MachineOperatorBuilder::NO_FLAGS,
        );
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            199
        );
        expect_eq_4!(
            control.p(),
            Ptr::to(&mut r.replacement()),
            c"control",
            c"r.replacement()",
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            200
        );
        expect_that_4!(
            branch.p(),
            c"branch",
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            201
        );
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND0_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_merge_of_unused_diamond0_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeOfUnusedDiamond0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 190)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 190), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 190), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestMergeOfUnusedDiamond0Test>(TestFactoryImpl::<CommonOperatorReducerTestMergeOfUnusedDiamond0Test>::new_common_operator_reducer_test_merge_of_unused_diamond0_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestMergeOfUnusedDiamond0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND0_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Merge
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestMergeOfUnusedDiamond0TestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond0Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond0Test),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond0Test),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond0Test),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond0Test),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond0Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND0_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestMergeOfUnusedDiamond0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestMergeOfUnusedDiamond0TestVtable {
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
pub struct CommonOperatorReducerTestMergeOfUnusedDiamond1Test {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestMergeOfUnusedDiamond1Test, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestMergeOfUnusedDiamond1Test {
    pub unsafe fn test_body(&self) {
        let value = self.parameter(0);
        let control = self.graph().start();
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            value,
            control,
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let r = self.reduce(
            self.graph().new_node_with_2_nodes(self.common().merge(2), if_false, if_true),
            BranchSemantics::JS,
            MachineOperatorBuilder::NO_FLAGS,
        );
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            214
        );
        expect_eq_4!(
            control.p(),
            Ptr::to(&mut r.replacement()),
            c"control",
            c"r.replacement()",
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            215
        );
        expect_that_4!(
            branch.p(),
            c"branch",
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            216
        );
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_merge_of_unused_diamond1_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeOfUnusedDiamond1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 205)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 205), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 205), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestMergeOfUnusedDiamond1Test>(TestFactoryImpl::<CommonOperatorReducerTestMergeOfUnusedDiamond1Test>::new_common_operator_reducer_test_merge_of_unused_diamond1_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestMergeOfUnusedDiamond1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestMergeOfUnusedDiamond1TestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond1Test),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond1Test),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond1Test),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond1Test),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond1Test),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestMergeOfUnusedDiamond1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_MERGE_OF_UNUSED_DIAMOND1_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestMergeOfUnusedDiamond1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestMergeOfUnusedDiamond1TestVtable {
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

// -----------------------------------------------------------------------------
// effect_phi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestEffectPhiWithMergeTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestEffectPhiWithMergeTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestEffectPhiWithMergeTest {
    pub unsafe fn test_body(&self) {
        let max_inputs: i32 = 64;
        rt::local!(inputs, [Ptr<Node>; 64]);
        let input = self.graph().new_node_2(OP0.p());
        let mut input_count_i: i32 = 2;
        while input_count_i <= max_inputs - 1 {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                            228,
                            t.shl_i8_array::<12>(Ptr::new(rt::literal(b"input_count\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(input_count),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !input_count_done {
                        {
                            let value_input_count = input_count.wrapping_sub(1);
                            for i in 0..value_input_count {
                                *inputs.cast::<Ptr<Node>>().offset(i as isize).m() = self.graph().start();
                            }
                            let merge = self.graph().new_node_with_input_count(
                                self.common().merge(value_input_count),
                                value_input_count,
                                inputs.cast(),
                                false,
                            );
                            for i in 0..value_input_count {
                                *inputs.cast::<Ptr<Node>>().offset(i as isize).m() = input;
                            }
                            *inputs.cast::<Ptr<Node>>().offset(value_input_count as isize).m() = merge;
                            rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
                            expect_call!(merge, editor, 240);
                            let r = self.reduce_advanced_reducer_editor(
                                editor.cast(),
                                self.graph().new_node_with_input_count(
                                    self.common().effect_phi(value_input_count),
                                    input_count,
                                    inputs.cast(),
                                    false,
                                ),
                                BranchSemantics::JS,
                                MachineOperatorBuilder::NO_FLAGS,
                            );
                            assert_true!(
                                r.changed(),
                                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                                c"r.Changed()",
                                246
                            );
                            expect_eq_5!(
                                input.p(),
                                Ptr::to(&mut r.replacement()),
                                c"input",
                                c"r.replacement()",
                                c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                                247
                            );
                        }
                        input_count_done = true;
                    }
                }
            }
            input_count_i += 1;
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_MERGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_effect_phi_with_merge_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"EffectPhiWithMerge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 224)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 224), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 224), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestEffectPhiWithMergeTest>(TestFactoryImpl::<CommonOperatorReducerTestEffectPhiWithMergeTest>::new_common_operator_reducer_test_effect_phi_with_merge_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestEffectPhiWithMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_MERGE_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // effect_phi
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestEffectPhiWithMergeTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithMergeTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithMergeTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithMergeTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithMergeTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithMergeTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestEffectPhiWithMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestEffectPhiWithMergeTestVtable {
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
pub struct CommonOperatorReducerTestEffectPhiWithLoopTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestEffectPhiWithLoopTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestEffectPhiWithLoopTest {
    pub unsafe fn test_body(&self) {
        let e0 = self.graph().new_node_2(OP0.p());
        let loop_ = self.graph().new_node_with_2_nodes(
            self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
            self.graph().start(),
            self.graph().start(),
        );
        loop_.replace_input(1, loop_);
        let ephi = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), e0, e0, loop_);
        ephi.replace_input(1, ephi);
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(loop_);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            editor.gmock_revisit(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function<*const __policy_storage, *mut Node>>(
                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                    260,
                    c"editor".p(),
                    c"Revisit(loop)".p(),
                );
        }
        let r = self.reduce_advanced_reducer_editor(
            editor.cast(),
            ephi,
            BranchSemantics::JS,
            MachineOperatorBuilder::NO_FLAGS,
        );
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            262
        );
        expect_eq_5!(
            e0.p(),
            Ptr::to(&mut r.replacement()),
            c"e0",
            c"r.replacement()",
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            263
        );
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_effect_phi_with_loop_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"EffectPhiWithLoop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 252)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 252), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 252), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestEffectPhiWithLoopTest>(TestFactoryImpl::<CommonOperatorReducerTestEffectPhiWithLoopTest>::new_common_operator_reducer_test_effect_phi_with_loop_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestEffectPhiWithLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestEffectPhiWithLoopTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithLoopTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithLoopTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithLoopTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithLoopTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithLoopTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestEffectPhiWithLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_EFFECT_PHI_WITH_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestEffectPhiWithLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestEffectPhiWithLoopTestVtable {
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

// -----------------------------------------------------------------------------
// Phi

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestPhiWithMergeTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestPhiWithMergeTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestPhiWithMergeTest {
    pub unsafe fn test_body(&self) {
        let max_inputs: i32 = 64;
        rt::local!(inputs, [Ptr<Node>; 64]);
        let input = self.graph().new_node_2(OP0.p());
        let mut input_count_i: i32 = 2;
        while input_count_i <= max_inputs - 1 {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                            275,
                            t.shl_i8_array::<12>(Ptr::new(rt::literal(b"input_count\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(input_count),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !input_count_done {
                        let value_input_count = input_count.wrapping_sub(1);
                        for rep in rt::values_in(MACHINE_REPRESENTATIONS.p()) {
                            let mut rep_done = false;
                            while !rep_done {
                                rt::local!(gtest_trace_2, ScopedTrace);
                                {
                                    rt::object!(t = Message::construct());
                                    gtest_trace_2.construct_message(
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                                        277,
                                        t.shl_i8_array::<4>(Ptr::new(rt::literal(b"rep\0")))
                                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                            .shl_2(rep),
                                    );
                                }
                                let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                while !rep_done {
                                    {
                                        for i in 0..value_input_count {
                                            *inputs.cast::<Ptr<Node>>().offset(i as isize).m() = self.graph().start();
                                        }
                                        let merge = self.graph().new_node_with_input_count(
                                            self.common().merge(value_input_count),
                                            value_input_count,
                                            inputs.cast(),
                                            false,
                                        );
                                        for i in 0..value_input_count {
                                            *inputs.cast::<Ptr<Node>>().offset(i as isize).m() = input;
                                        }
                                        *inputs.cast::<Ptr<Node>>().offset(value_input_count as isize).m() = merge;
                                        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
                                        expect_call!(merge, editor, 288);
                                        let r = self.reduce_advanced_reducer_editor(
                                            editor.cast(),
                                            self.graph().new_node_with_input_count(
                                                self.common().phi(rep, value_input_count),
                                                input_count,
                                                inputs.cast(),
                                                false,
                                            ),
                                            BranchSemantics::JS,
                                            MachineOperatorBuilder::NO_FLAGS,
                                        );
                                        assert_true!(
                                            r.changed(),
                                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                                            c"r.Changed()",
                                            294
                                        );
                                        expect_eq_5!(
                                            input.p(),
                                            Ptr::to(&mut r.replacement()),
                                            c"input",
                                            c"r.replacement()",
                                            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                                            295
                                        );
                                    }
                                    rep_done = true;
                                }
                            }
                        }
                        input_count_done = true;
                    }
                }
            }
            input_count_i += 1;
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_MERGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_phi_with_merge_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PhiWithMerge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 271)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 271), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 271), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestPhiWithMergeTest>(TestFactoryImpl::<CommonOperatorReducerTestPhiWithMergeTest>::new_common_operator_reducer_test_phi_with_merge_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestPhiWithMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_MERGE_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Phi
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestPhiWithMergeTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestPhiWithMergeTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestPhiWithMergeTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestPhiWithMergeTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestPhiWithMergeTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestPhiWithMergeTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestPhiWithMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestPhiWithMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestPhiWithMergeTestVtable {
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
pub struct CommonOperatorReducerTestPhiWithLoopTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestPhiWithLoopTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestPhiWithLoopTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let loop_ = self.graph().new_node_with_2_nodes(
            self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
            self.graph().start(),
            self.graph().start(),
        );
        loop_.replace_input(1, loop_);
        let phi =
            self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), p0, p0, loop_);
        phi.replace_input(1, phi);
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(loop_);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            editor.gmock_revisit(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function<*const __policy_storage, *mut Node>>(
                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                    310,
                    c"editor".p(),
                    c"Revisit(loop)".p(),
                );
        }
        let r = self.reduce_advanced_reducer_editor(
            editor.cast(),
            phi,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
        );
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            312
        );
        expect_eq_5!(
            p0.p(),
            Ptr::to(&mut r.replacement()),
            c"p0",
            c"r.replacement()",
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            313
        );
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_phi_with_loop_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PhiWithLoop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 301)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 301), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 301), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestPhiWithLoopTest>(TestFactoryImpl::<CommonOperatorReducerTestPhiWithLoopTest>::new_common_operator_reducer_test_phi_with_loop_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestPhiWithLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestPhiWithLoopTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestPhiWithLoopTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestPhiWithLoopTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestPhiWithLoopTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestPhiWithLoopTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestPhiWithLoopTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestPhiWithLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_WITH_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestPhiWithLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestPhiWithLoopTestVtable {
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
pub struct CommonOperatorReducerTestPhiToFloat32AbsTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestPhiToFloat32AbsTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestPhiToFloat32AbsTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let c0 = self.float32_constant(0.0f64 as f32);
        let check = self.graph().new_node_with_2_nodes(self.machine().float32_less_than(), c0, p0);
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            self.graph().start(),
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let vtrue = p0;
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let vfalse = self.graph().new_node_with_2_nodes(self.machine().float32_sub(), c0, p0);
        let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
        let phi = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Float32, 2),
            vtrue,
            vfalse,
            merge,
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        expect_call!(merge, editor, 330);
        let r = self.reduce_advanced_reducer_editor(
            editor.cast(),
            phi,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
        );
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            332
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_float32_abs(t));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_3 = make_predicate_formatter_from_matcher(t_2)
            );
            t_3.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                    333,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT32_ABS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_phi_to_float32_abs_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT32_ABS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PhiToFloat32Abs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 317)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 317), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 317), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestPhiToFloat32AbsTest>(TestFactoryImpl::<CommonOperatorReducerTestPhiToFloat32AbsTest>::new_common_operator_reducer_test_phi_to_float32_abs_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestPhiToFloat32AbsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT32_ABS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestPhiToFloat32AbsTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat32AbsTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat32AbsTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat32AbsTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat32AbsTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat32AbsTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat32AbsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT32_ABS_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestPhiToFloat32AbsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestPhiToFloat32AbsTestVtable {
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
pub struct CommonOperatorReducerTestPhiToFloat64AbsTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestPhiToFloat64AbsTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestPhiToFloat64AbsTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let c0 = self.float64_constant(0.0);
        let check = self.graph().new_node_with_2_nodes(self.machine().float64_less_than(), c0, p0);
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            check,
            self.graph().start(),
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let vtrue = p0;
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let vfalse = self.graph().new_node_with_2_nodes(self.machine().float64_sub(), c0, p0);
        let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
        let phi = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Float64, 2),
            vtrue,
            vfalse,
            merge,
        );
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        expect_call!(merge, editor, 350);
        let r = self.reduce_advanced_reducer_editor(
            editor.cast(),
            phi,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
        );
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            352
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_float64_abs(t));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_3 = make_predicate_formatter_from_matcher(t_2)
            );
            t_3.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                    353,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT64_ABS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_phi_to_float64_abs_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT64_ABS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PhiToFloat64Abs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 337)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 337), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 337), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestPhiToFloat64AbsTest>(TestFactoryImpl::<CommonOperatorReducerTestPhiToFloat64AbsTest>::new_common_operator_reducer_test_phi_to_float64_abs_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestPhiToFloat64AbsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT64_ABS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestPhiToFloat64AbsTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat64AbsTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat64AbsTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat64AbsTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat64AbsTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat64AbsTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestPhiToFloat64AbsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_PHI_TO_FLOAT64_ABS_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestPhiToFloat64AbsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestPhiToFloat64AbsTestVtable {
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

// -----------------------------------------------------------------------------
// Return

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest {
    pub unsafe fn test_body(&self) {
        let cond = self.parameter(2);
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            cond,
            self.graph().start(),
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let etrue = self.graph().start();
        let vtrue = self.parameter(0);
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let efalse = self.graph().start();
        let vfalse = self.parameter(1);
        let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
        let ephi = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue, efalse, merge);
        let phi = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Tagged, 2),
            vtrue,
            vfalse,
            merge,
        );
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, phi, ephi, merge);
        self.graph().set_end(self.graph().new_node_with_node(self.common().end(1), ret_));
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(merge);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            is_dead(t_2.p());
            rt::temp!(t_3, MockSpec_3);
            editor.gmock_replace(t_3.p(), a, t_2.live());
            t_3.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 379, c"editor".p(), c"Replace(merge, IsDead())".p());
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(self.graph().end());
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            editor.gmock_revisit(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function<*const __policy_storage, *mut Node>>(
                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                    380,
                    c"editor".p(),
                    c"Revisit(graph()->end())".p(),
                )
                .times_i32(2);
        }
        let r = self.reduce_advanced_reducer_editor(
            editor.cast(),
            ret_,
            BranchSemantics::JS,
            MachineOperatorBuilder::NO_FLAGS,
        );
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            382
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = is_dead());
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_2 = make_predicate_formatter_from_matcher(t)
                );
                t_2.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                        383,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(ret_));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(vtrue));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(etrue));
            rt::object!(Matcher<Ptr<Node>>, t_4 = <Matcher<Ptr<Node>>>::construct_from_value(if_true));
            rt::object!(Matcher<Ptr<Node>>, t_5 = is_return(t_2, t_3, t_4));
            rt::object!(Matcher<Ptr<Node>>, t_6 = <Matcher<Ptr<Node>>>::construct_from_value(vfalse));
            rt::object!(Matcher<Ptr<Node>>, t_7 = <Matcher<Ptr<Node>>>::construct_from_value(efalse));
            rt::object!(Matcher<Ptr<Node>>, t_8 = <Matcher<Ptr<Node>>>::construct_from_value(if_false));
            rt::object!(Matcher<Ptr<Node>>, t_9 = is_return(t_6, t_7, t_8));
            rt::object!(Matcher<Ptr<Node>>, t_10 = is_end_with_control1_matcher_and_control2_matcher(t, t_5, t_9));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_11 = make_predicate_formatter_from_matcher(t_10)
            );
            t_11.call(gtest_ar.p(), c"graph()->end()".p(), Ptr::to(&mut self.graph().end()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                    385,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_return_with_phi_and_effect_phi_and_merge_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnWithPhiAndEffectPhiAndMerge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 361)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 361), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 361), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest>(TestFactoryImpl::<CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest>::new_common_operator_reducer_test_return_with_phi_and_effect_phi_and_merge_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Return
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest),
    pub setup: unsafe fn(
        *mut CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestReturnWithPhiAndEffectPhiAndMergeTestVtable {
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
pub struct CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest {
    pub unsafe fn test_body(&self) {
        let cond = self.parameter(2);
        let branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            cond,
            self.graph().start(),
        );
        let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
        let etrue = self.graph().start();
        let vtrue1 = self.parameter(0);
        let vtrue2 = self.parameter(1);
        let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
        let efalse = self.graph().start();
        let vfalse1 = self.parameter(1);
        let vfalse2 = self.parameter(0);
        let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
        let ephi = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue, efalse, merge);
        let phi1 = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Tagged, 2),
            vtrue1,
            vfalse1,
            merge,
        );
        let phi2 = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Tagged, 2),
            vtrue2,
            vfalse2,
            merge,
        );
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let ret_ = self.graph().new_node_with_5_nodes(self.common().return_(2), zero, phi1, phi2, ephi, merge);
        self.graph().set_end(self.graph().new_node_with_node(self.common().end(1), ret_));
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        let r = self.reduce_advanced_reducer_editor(
            editor.cast(),
            ret_,
            BranchSemantics::JS,
            MachineOperatorBuilder::NO_FLAGS,
        );
        // For now a return with multiple return values should not be reduced.
        assert_true_2!(
            !r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"!r.Changed()",
            413
        );
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_MULTI_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_multi_return_with_phi_and_effect_phi_and_merge_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_MULTI_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MultiReturnWithPhiAndEffectPhiAndMerge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 388)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 388), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 388), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest>(TestFactoryImpl::<CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest>::new_common_operator_reducer_test_multi_return_with_phi_and_effect_phi_and_merge_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            COMMON_OPERATOR_REDUCER_TEST_MULTI_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest),
    pub setup: unsafe fn(
        *mut CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_MULTI_RETURN_WITH_PHI_AND_EFFECT_PHI_AND_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestMultiReturnWithPhiAndEffectPhiAndMergeTestVtable {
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

// -----------------------------------------------------------------------------
// Select

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithSameThenAndElseTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestSelectWithSameThenAndElseTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestSelectWithSameThenAndElseTest {
    pub unsafe fn test_body(&self) {
        let input = self.graph().new_node_2(OP0.p());
        for hint in rt::values_in(BRANCH_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                        422,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(hint),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !hint_done {
                    for rep in rt::values_in(MACHINE_REPRESENTATIONS.p()) {
                        let mut rep_done = false;
                        while !rep_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                                    423,
                                    t.shl_i8_array::<4>(Ptr::new(rt::literal(b"rep\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(rep),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !rep_done {
                                {
                                    let r = self.reduce(
                                        self.graph().new_node_with_3_nodes(
                                            self.common().select(rep, hint, BranchSemantics::Unspecified),
                                            input,
                                            input,
                                            input,
                                        ),
                                        BranchSemantics::JS,
                                        MachineOperatorBuilder::NO_FLAGS,
                                    );
                                    assert_true!(
                                        r.changed(),
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                                        c"r.Changed()",
                                        427
                                    );
                                    expect_eq_5!(
                                        input.p(),
                                        Ptr::to(&mut r.replacement()),
                                        c"input",
                                        c"r.replacement()",
                                        c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
                                        428
                                    );
                                }
                                rep_done = true;
                            }
                        }
                    }
                    hint_done = true;
                }
            }
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_SAME_THEN_AND_ELSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_select_with_same_then_and_else_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_SAME_THEN_AND_ELSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SelectWithSameThenAndElse".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 420)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 420), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 420), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestSelectWithSameThenAndElseTest>(TestFactoryImpl::<CommonOperatorReducerTestSelectWithSameThenAndElseTest>::new_common_operator_reducer_test_select_with_same_then_and_else_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestSelectWithSameThenAndElseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_SAME_THEN_AND_ELSE_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Select
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithSameThenAndElseTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSelectWithSameThenAndElseTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSelectWithSameThenAndElseTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSelectWithSameThenAndElseTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSelectWithSameThenAndElseTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSelectWithSameThenAndElseTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestSelectWithSameThenAndElseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_SAME_THEN_AND_ELSE_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSelectWithSameThenAndElseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestSelectWithSameThenAndElseTestVtable {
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
pub struct CommonOperatorReducerTestSelectWithInt32ZeroConstantTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestSelectWithInt32ZeroConstantTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestSelectWithInt32ZeroConstantTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let p1 = self.parameter(1);
        let select = self.graph().new_node_with_3_nodes(
            self.common().select(MachineRepresentation::Tagged, BranchHint::None, BranchSemantics::Unspecified),
            self.int32_constant(0),
            p0,
            p1,
        );
        let r = self.reduce(select, BranchSemantics::Machine, MachineOperatorBuilder::NO_FLAGS);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            441
        );
        expect_eq_5!(
            p1.p(),
            Ptr::to(&mut r.replacement()),
            c"p1",
            c"r.replacement()",
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            442
        );
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ZERO_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_select_with_int32_zero_constant_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ZERO_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SelectWithInt32ZeroConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 434)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 434), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 434), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestSelectWithInt32ZeroConstantTest>(TestFactoryImpl::<CommonOperatorReducerTestSelectWithInt32ZeroConstantTest>::new_common_operator_reducer_test_select_with_int32_zero_constant_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestSelectWithInt32ZeroConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ZERO_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithInt32ZeroConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32ZeroConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32ZeroConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32ZeroConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32ZeroConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32ZeroConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32ZeroConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ZERO_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSelectWithInt32ZeroConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestSelectWithInt32ZeroConstantTestVtable {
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
pub struct CommonOperatorReducerTestSelectWithInt32OneConstantTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestSelectWithInt32OneConstantTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestSelectWithInt32OneConstantTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let p1 = self.parameter(1);
        let select = self.graph().new_node_with_3_nodes(
            self.common().select(MachineRepresentation::Tagged, BranchHint::None, BranchSemantics::Unspecified),
            self.int32_constant(1),
            p0,
            p1,
        );
        let r = self.reduce(select, BranchSemantics::Machine, MachineOperatorBuilder::NO_FLAGS);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            453
        );
        expect_eq_5!(
            p0.p(),
            Ptr::to(&mut r.replacement()),
            c"p0",
            c"r.replacement()",
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            454
        );
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ONE_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_select_with_int32_one_constant_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ONE_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SelectWithInt32OneConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 446)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 446), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 446), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestSelectWithInt32OneConstantTest>(TestFactoryImpl::<CommonOperatorReducerTestSelectWithInt32OneConstantTest>::new_common_operator_reducer_test_select_with_int32_one_constant_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestSelectWithInt32OneConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ONE_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithInt32OneConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32OneConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32OneConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32OneConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32OneConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32OneConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestSelectWithInt32OneConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_INT32_ONE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSelectWithInt32OneConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestSelectWithInt32OneConstantTestVtable {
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
pub struct CommonOperatorReducerTestSelectWithFalseConstantTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestSelectWithFalseConstantTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestSelectWithFalseConstantTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let p1 = self.parameter(1);
        let select = self.graph().new_node_with_3_nodes(
            self.common().select(MachineRepresentation::Tagged, BranchHint::None, BranchSemantics::Unspecified),
            self.false_constant(),
            p0,
            p1,
        );
        let r = self.reduce(select, BranchSemantics::JS, MachineOperatorBuilder::NO_FLAGS);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            465
        );
        expect_eq_5!(
            p1.p(),
            Ptr::to(&mut r.replacement()),
            c"p1",
            c"r.replacement()",
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            466
        );
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_FALSE_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_select_with_false_constant_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_FALSE_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SelectWithFalseConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 458)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 458), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 458), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestSelectWithFalseConstantTest>(TestFactoryImpl::<CommonOperatorReducerTestSelectWithFalseConstantTest>::new_common_operator_reducer_test_select_with_false_constant_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestSelectWithFalseConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_FALSE_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithFalseConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSelectWithFalseConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSelectWithFalseConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSelectWithFalseConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSelectWithFalseConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSelectWithFalseConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestSelectWithFalseConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_FALSE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSelectWithFalseConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestSelectWithFalseConstantTestVtable {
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
pub struct CommonOperatorReducerTestSelectWithTrueConstantTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestSelectWithTrueConstantTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestSelectWithTrueConstantTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let p1 = self.parameter(1);
        let select = self.graph().new_node_with_3_nodes(
            self.common().select(MachineRepresentation::Tagged, BranchHint::None, BranchSemantics::Unspecified),
            self.true_constant(),
            p0,
            p1,
        );
        let r = self.reduce(select, BranchSemantics::JS, MachineOperatorBuilder::NO_FLAGS);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            476
        );
        expect_eq_5!(
            p0.p(),
            Ptr::to(&mut r.replacement()),
            c"p0",
            c"r.replacement()",
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            477
        );
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_TRUE_CONSTANT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_select_with_true_constant_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_TRUE_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SelectWithTrueConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 470)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 470), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 470), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestSelectWithTrueConstantTest>(TestFactoryImpl::<CommonOperatorReducerTestSelectWithTrueConstantTest>::new_common_operator_reducer_test_select_with_true_constant_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestSelectWithTrueConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_TRUE_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectWithTrueConstantTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSelectWithTrueConstantTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSelectWithTrueConstantTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSelectWithTrueConstantTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSelectWithTrueConstantTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSelectWithTrueConstantTest),
    pub setup:
        unsafe fn(*mut CommonOperatorReducerTestSelectWithTrueConstantTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_WITH_TRUE_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSelectWithTrueConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestSelectWithTrueConstantTestVtable {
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
pub struct CommonOperatorReducerTestSelectToFloat32AbsTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestSelectToFloat32AbsTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestSelectToFloat32AbsTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let c0 = self.float32_constant(0.0f64 as f32);
        let check = self.graph().new_node_with_2_nodes(self.machine().float32_less_than(), c0, p0);
        let select = self.graph().new_node_with_3_nodes(
            self.common().select(MachineRepresentation::Float32, BranchHint::None, BranchSemantics::Unspecified),
            check,
            p0,
            self.graph().new_node_with_2_nodes(self.machine().float32_sub(), c0, p0),
        );
        let r = self.reduce(select, BranchSemantics::Machine, MachineOperatorBuilder::NO_FLAGS);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            489
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_float32_abs(t));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_3 = make_predicate_formatter_from_matcher(t_2)
            );
            t_3.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                    490,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT32_ABS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_select_to_float32_abs_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT32_ABS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SelectToFloat32Abs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 481)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 481), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestSelectToFloat32AbsTest>(TestFactoryImpl::<CommonOperatorReducerTestSelectToFloat32AbsTest>::new_common_operator_reducer_test_select_to_float32_abs_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestSelectToFloat32AbsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT32_ABS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectToFloat32AbsTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat32AbsTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat32AbsTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat32AbsTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat32AbsTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat32AbsTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat32AbsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT32_ABS_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSelectToFloat32AbsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestSelectToFloat32AbsTestVtable {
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
pub struct CommonOperatorReducerTestSelectToFloat64AbsTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestSelectToFloat64AbsTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestSelectToFloat64AbsTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let c0 = self.float64_constant(0.0);
        let check = self.graph().new_node_with_2_nodes(self.machine().float64_less_than(), c0, p0);
        let select = self.graph().new_node_with_3_nodes(
            self.common().select(MachineRepresentation::Float64, BranchHint::None, BranchSemantics::Unspecified),
            check,
            p0,
            self.graph().new_node_with_2_nodes(self.machine().float64_sub(), c0, p0),
        );
        let r = self.reduce(select, BranchSemantics::Machine, MachineOperatorBuilder::NO_FLAGS);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            502
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_float64_abs(t));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_3 = make_predicate_formatter_from_matcher(t_2)
            );
            t_3.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(),
                    503,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT64_ABS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_select_to_float64_abs_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT64_ABS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SelectToFloat64Abs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 494)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 494), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 494), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestSelectToFloat64AbsTest>(TestFactoryImpl::<CommonOperatorReducerTestSelectToFloat64AbsTest>::new_common_operator_reducer_test_select_to_float64_abs_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestSelectToFloat64AbsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT64_ABS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSelectToFloat64AbsTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat64AbsTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat64AbsTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat64AbsTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat64AbsTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat64AbsTest),
    pub setup: unsafe fn(*mut CommonOperatorReducerTestSelectToFloat64AbsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SELECT_TO_FLOAT64_ABS_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSelectToFloat64AbsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestSelectToFloat64AbsTestVtable {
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

// -----------------------------------------------------------------------------
// Switch

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest {
    pub unsafe fn test_body(&self) {
        let control = self.graph().start();
        let sw = self.graph().new_node_with_2_nodes(self.common().switch(2), self.int32_constant(1), control);
        let if_1 = self.graph().new_node_with_node(self.common().if_value(1, 0, BranchHint::None), sw);
        self.graph().new_node_with_node(self.common().if_default(BranchHint::None), sw);
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(if_1);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(control);
            rt::temp!(t_3, MockSpec_3);
            editor.gmock_replace(t_3.p(), a, t_2.live());
            t_3.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 517, c"editor".p(), c"Replace(if_1, control)".p());
        }
        let r = self.reduce_advanced_reducer_editor(
            editor.cast(),
            sw,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
        );
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            519
        );
        expect_that_4!(
            Ptr::to(&mut r.replacement()),
            c"r.replacement()",
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            520
        );
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_WITH_DEFAULT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_switch_input_matches_case_with_default_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_WITH_DEFAULT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SwitchInputMatchesCaseWithDefault".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 509)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 509), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 509), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest>(TestFactoryImpl::<CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest>::new_common_operator_reducer_test_switch_input_matches_case_with_default_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_WITH_DEFAULT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Switch
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest),
    pub setup: unsafe fn(
        *mut CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_WITH_DEFAULT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestSwitchInputMatchesCaseWithDefaultTestVtable {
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
pub struct CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest {
    pub unsafe fn test_body(&self) {
        let control = self.graph().start();
        let sw = self.graph().new_node_with_2_nodes(self.common().switch(2), self.int32_constant(0), control);
        self.graph().new_node_with_node(self.common().if_value(1, 0, BranchHint::None), sw);
        let if_default = self.graph().new_node_with_node(self.common().if_default(BranchHint::None), sw);
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(if_default);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(control);
            rt::temp!(t_3, MockSpec_3);
            editor.gmock_replace(t_3.p(), a, t_2.live());
            t_3.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 531, c"editor".p(), c"Replace(if_default, control)".p());
        }
        let r = self.reduce_advanced_reducer_editor(
            editor.cast(),
            sw,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
        );
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            533
        );
        expect_that_4!(
            Ptr::to(&mut r.replacement()),
            c"r.replacement()",
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            534
        );
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_DEFAULT_WITH_CASE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_switch_input_matches_default_with_case_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_DEFAULT_WITH_CASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SwitchInputMatchesDefaultWithCase".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 523)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 523), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 523), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest>(TestFactoryImpl::<CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest>::new_common_operator_reducer_test_switch_input_matches_default_with_case_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_DEFAULT_WITH_CASE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest),
    pub setup: unsafe fn(
        *mut CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_DEFAULT_WITH_CASE_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestSwitchInputMatchesDefaultWithCaseTestVtable {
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
pub struct CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest {
    pub base: CommonOperatorReducerTest,
}

rt::derives!(CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest, base: CommonOperatorReducerTest);

impl CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest {
    pub unsafe fn test_body(&self) {
        let control = self.graph().start();
        let sw = self.graph().new_node_with_2_nodes(self.common().switch(3), self.int32_constant(0), control);
        let if_0 = self.graph().new_node_with_node(self.common().if_value(0, 0, BranchHint::None), sw);
        self.graph().new_node_with_node(self.common().if_value(1, 0, BranchHint::None), sw);
        self.graph().new_node_with_node(self.common().if_default(BranchHint::None), sw);
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(if_0);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(control);
            rt::temp!(t_3, MockSpec_3);
            editor.gmock_replace(t_3.p(), a, t_2.live());
            t_3.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 546, c"editor".p(), c"Replace(if_0, control)".p());
        }
        let r = self.reduce_advanced_reducer_editor(
            editor.cast(),
            sw,
            BranchSemantics::Machine,
            MachineOperatorBuilder::NO_FLAGS,
        );
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            c"r.Changed()",
            548
        );
        expect_that_4!(
            Ptr::to(&mut r.replacement()),
            c"r.replacement()",
            c"../../test/unittests/compiler/common-operator-reducer-unittest.cc",
            549
        );
    }
}

pub static COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_EXTRA_CASE_WITH_DEFAULT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_common_operator_reducer_test_switch_input_matches_case_extra_case_with_default_test_test_info() {
    *COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_EXTRA_CASE_WITH_DEFAULT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CommonOperatorReducerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SwitchInputMatchesCaseExtraCaseWithDefault".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 537)).0), get_type_id_common_operator_reducer_test(), SuiteApiResolver::<CommonOperatorReducerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 537), SuiteApiResolver::<CommonOperatorReducerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/common-operator-reducer-unittest.cc".p(), 537), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest>(TestFactoryImpl::<CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest>::new_common_operator_reducer_test_switch_input_matches_case_extra_case_with_default_test())).0).release().cast())
    };
}

impl CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CommonOperatorReducerTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_EXTRA_CASE_WITH_DEFAULT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CommonOperatorReducerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTestVtable {
    pub destroy: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest),
    pub delete: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest),
    pub set_up: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest),
    pub tear_down: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest),
    pub test_body: unsafe fn(*mut CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest),
    pub setup: unsafe fn(
        *mut CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMMON_OPERATOR_REDUCER_TEST_SWITCH_INPUT_MATCHES_CASE_EXTRA_CASE_WITH_DEFAULT_TEST_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CommonOperatorReducerTestSwitchInputMatchesCaseExtraCaseWithDefaultTestVtable {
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
