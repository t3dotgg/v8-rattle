// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/dead-code-elimination-unittest.cc

use std::ptr;
use crate::lib::functional::{__policy_storage, function, function_5};
use crate::lib::memory::{
    UniquePtrDeadCodeEliminationTestBranchWithDeadControlInputTest,
    UniquePtrDeadCodeEliminationTestEffectPhiWithDeadControlInputTest,
    UniquePtrDeadCodeEliminationTestEndWithDeadAndStartTest, UniquePtrDeadCodeEliminationTestEndWithOnlyDeadInputsTest,
    UniquePtrDeadCodeEliminationTestGeneralDeadPropagationTest,
    UniquePtrDeadCodeEliminationTestIfExceptionWithDeadControlInputTest,
    UniquePtrDeadCodeEliminationTestIfFalseWithDeadInputTest,
    UniquePtrDeadCodeEliminationTestIfSuccessWithDeadInputTest,
    UniquePtrDeadCodeEliminationTestIfTrueWithDeadInputTest,
    UniquePtrDeadCodeEliminationTestLoopWithDeadFirstInputTest,
    UniquePtrDeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest,
    UniquePtrDeadCodeEliminationTestLoopWithOnlyDeadInputsTest,
    UniquePtrDeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest,
    UniquePtrDeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest,
    UniquePtrDeadCodeEliminationTestMergeWithOnlyDeadInputsTest,
    UniquePtrDeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest,
    UniquePtrDeadCodeEliminationTestPhiWithDeadControlInputTest,
    UniquePtrDeadCodeEliminationTestTerminateWithDeadControlInputTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::tuple::{TupleMatcher, tuple_1, tuple_2};
use crate::src::base::flags::Flags;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::BranchSemantics;
use crate::src::compiler::dead_code_elimination::DeadCodeElimination;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{AdvancedReducerEditor, Reduction};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::test_::unittests::compiler::graph_reducer_unittest::MockAdvancedReducerEditor;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{is_dead, is_effect_phi, is_end, is_loop, is_merge, is_phi};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_dead_code_elimination_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, expect_that_4,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_nice_strict::StrictMock;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{MockSpec, MockSpec_3};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_eq_5,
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
pub struct DeadCodeEliminationTest {
    pub base: GraphTest,
}

rt::derives!(DeadCodeEliminationTest, base: GraphTest);

impl DeadCodeEliminationTest {
    #[inline]
    pub unsafe fn construct(&self, num_parameters: i32) {
        GraphTest::construct(self, num_parameters);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }

    #[inline]
    pub unsafe fn reduce_advanced_reducer_editor(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        node: Ptr<Node>,
    ) -> Reduction {
        rt::local!(reducer = DeadCodeElimination::construct(editor, self.graph(), self.common(), self.zone()));
        reducer.reduce(node)
    }

    #[inline]
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        self.reduce_advanced_reducer_editor(editor.cast(), node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_VTABLE: rt::Const<(rt::VTable<DeadCodeEliminationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeadCodeEliminationTestVtable {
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

pub const MAX_INPUTS: i32 = 16;

pub static OP0: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_op0() {
    OP0.start().construct(
        0,
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        c"Op0".p(),
        1,
        1,
        1,
        1,
        1,
        1,
    );
}

// -----------------------------------------------------------------------------
// General dead propagation

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestGeneralDeadPropagationTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestGeneralDeadPropagationTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestGeneralDeadPropagationTest {
    pub unsafe fn test_body(&self) {
        let value = self.parameter(0);
        let effect = self.graph().start();
        let dead = self.graph().new_node_2(self.common().dead());
        let node = self.graph().new_node_with_3_nodes(OP0.p(), value, effect, dead);
        let r = self.reduce(node);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            c"r.Changed()",
            65
        );
        expect_that_4!(
            Ptr::to(&mut r.replacement()),
            c"r.replacement()",
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            66
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"GeneralDeadPropagation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 59)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 59), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 59), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestGeneralDeadPropagationTest>(TestFactoryImpl::<DeadCodeEliminationTestGeneralDeadPropagationTest>::new_dead_code_elimination_test_general_dead_propagation_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestGeneralDeadPropagationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_GENERAL_DEAD_PROPAGATION_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // General dead propagation
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestGeneralDeadPropagationTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestGeneralDeadPropagationTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestGeneralDeadPropagationTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestGeneralDeadPropagationTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestGeneralDeadPropagationTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestGeneralDeadPropagationTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestGeneralDeadPropagationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_GENERAL_DEAD_PROPAGATION_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestGeneralDeadPropagationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestGeneralDeadPropagationTestVtable {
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
// Branch

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestBranchWithDeadControlInputTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestBranchWithDeadControlInputTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestBranchWithDeadControlInputTest {
    pub unsafe fn test_body(&self) {
        for hint in rt::values_in(TEST_BODY_HINTS.p()) {
            let mut hint_done = false;
            while !hint_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                        77,
                        t.shl_i8_array::<5>(Ptr::new(rt::literal(b"hint\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(hint),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !hint_done {
                    {
                        let r = self.reduce(self.graph().new_node_with_2_nodes(
                            self.common().branch(hint, BranchSemantics::Unspecified),
                            self.parameter(0),
                            self.graph().new_node_2(self.common().dead()),
                        ));
                        assert_true!(
                            r.changed(),
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
                            c"r.Changed()",
                            81
                        );
                        expect_that_4!(
                            Ptr::to(&mut r.replacement()),
                            c"r.replacement()",
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
                            82
                        );
                    }
                    hint_done = true;
                }
            }
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_BRANCH_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_branch_with_dead_control_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_BRANCH_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"BranchWithDeadControlInput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 74)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 74), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 74), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestBranchWithDeadControlInputTest>(TestFactoryImpl::<DeadCodeEliminationTestBranchWithDeadControlInputTest>::new_dead_code_elimination_test_branch_with_dead_control_input_test())).0).release().cast())
    };
}

pub static TEST_BODY_HINTS: rt::Const<[BranchHint; 3]> =
    rt::Const::new([BranchHint::None, BranchHint::True, BranchHint::False]);

impl DeadCodeEliminationTestBranchWithDeadControlInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_BRANCH_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Branch
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestBranchWithDeadControlInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestBranchWithDeadControlInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestBranchWithDeadControlInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestBranchWithDeadControlInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestBranchWithDeadControlInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestBranchWithDeadControlInputTest),
    pub setup:
        unsafe fn(*mut DeadCodeEliminationTestBranchWithDeadControlInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_BRANCH_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestBranchWithDeadControlInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestBranchWithDeadControlInputTestVtable {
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
// if_true

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfTrueWithDeadInputTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestIfTrueWithDeadInputTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestIfTrueWithDeadInputTest {
    pub unsafe fn test_body(&self) {
        let r = self.reduce(
            self.graph().new_node_with_node(self.common().if_true(), self.graph().new_node_2(self.common().dead())),
        );
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            c"r.Changed()",
            94
        );
        expect_that_4!(
            Ptr::to(&mut r.replacement()),
            c"r.replacement()",
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            95
        );
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_TRUE_WITH_DEAD_INPUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_if_true_with_dead_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_IF_TRUE_WITH_DEAD_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"IfTrueWithDeadInput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 91)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 91), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 91), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestIfTrueWithDeadInputTest>(TestFactoryImpl::<DeadCodeEliminationTestIfTrueWithDeadInputTest>::new_dead_code_elimination_test_if_true_with_dead_input_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestIfTrueWithDeadInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_IF_TRUE_WITH_DEAD_INPUT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // if_true
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfTrueWithDeadInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestIfTrueWithDeadInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestIfTrueWithDeadInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestIfTrueWithDeadInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestIfTrueWithDeadInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestIfTrueWithDeadInputTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestIfTrueWithDeadInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_TRUE_WITH_DEAD_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestIfTrueWithDeadInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestIfTrueWithDeadInputTestVtable {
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
// if_false

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfFalseWithDeadInputTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestIfFalseWithDeadInputTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestIfFalseWithDeadInputTest {
    pub unsafe fn test_body(&self) {
        let r = self.reduce(
            self.graph().new_node_with_node(self.common().if_false(), self.graph().new_node_2(self.common().dead())),
        );
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            c"r.Changed()",
            106
        );
        expect_that_4!(
            Ptr::to(&mut r.replacement()),
            c"r.replacement()",
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            107
        );
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_FALSE_WITH_DEAD_INPUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_if_false_with_dead_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_IF_FALSE_WITH_DEAD_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"IfFalseWithDeadInput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 103)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 103), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 103), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestIfFalseWithDeadInputTest>(TestFactoryImpl::<DeadCodeEliminationTestIfFalseWithDeadInputTest>::new_dead_code_elimination_test_if_false_with_dead_input_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestIfFalseWithDeadInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_IF_FALSE_WITH_DEAD_INPUT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // if_false
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfFalseWithDeadInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestIfFalseWithDeadInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestIfFalseWithDeadInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestIfFalseWithDeadInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestIfFalseWithDeadInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestIfFalseWithDeadInputTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestIfFalseWithDeadInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_FALSE_WITH_DEAD_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestIfFalseWithDeadInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestIfFalseWithDeadInputTestVtable {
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
// if_success

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfSuccessWithDeadInputTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestIfSuccessWithDeadInputTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestIfSuccessWithDeadInputTest {
    pub unsafe fn test_body(&self) {
        let r = self.reduce(
            self.graph().new_node_with_node(self.common().if_success(), self.graph().new_node_2(self.common().dead())),
        );
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            c"r.Changed()",
            118
        );
        expect_that_4!(
            Ptr::to(&mut r.replacement()),
            c"r.replacement()",
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            119
        );
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_SUCCESS_WITH_DEAD_INPUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_if_success_with_dead_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_IF_SUCCESS_WITH_DEAD_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"IfSuccessWithDeadInput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 115)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 115), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 115), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestIfSuccessWithDeadInputTest>(TestFactoryImpl::<DeadCodeEliminationTestIfSuccessWithDeadInputTest>::new_dead_code_elimination_test_if_success_with_dead_input_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestIfSuccessWithDeadInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_IF_SUCCESS_WITH_DEAD_INPUT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // if_success
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfSuccessWithDeadInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestIfSuccessWithDeadInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestIfSuccessWithDeadInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestIfSuccessWithDeadInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestIfSuccessWithDeadInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestIfSuccessWithDeadInputTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestIfSuccessWithDeadInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_SUCCESS_WITH_DEAD_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestIfSuccessWithDeadInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestIfSuccessWithDeadInputTestVtable {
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
// if_exception

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfExceptionWithDeadControlInputTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestIfExceptionWithDeadControlInputTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestIfExceptionWithDeadControlInputTest {
    pub unsafe fn test_body(&self) {
        let r = self.reduce(self.graph().new_node_with_2_nodes(
            self.common().if_exception(),
            self.graph().start(),
            self.graph().new_node_2(self.common().dead()),
        ));
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            c"r.Changed()",
            131
        );
        expect_that_4!(
            Ptr::to(&mut r.replacement()),
            c"r.replacement()",
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            132
        );
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_EXCEPTION_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_if_exception_with_dead_control_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_IF_EXCEPTION_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"IfExceptionWithDeadControlInput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 127)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 127), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 127), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestIfExceptionWithDeadControlInputTest>(TestFactoryImpl::<DeadCodeEliminationTestIfExceptionWithDeadControlInputTest>::new_dead_code_elimination_test_if_exception_with_dead_control_input_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestIfExceptionWithDeadControlInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_IF_EXCEPTION_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // if_exception
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestIfExceptionWithDeadControlInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestIfExceptionWithDeadControlInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestIfExceptionWithDeadControlInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestIfExceptionWithDeadControlInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestIfExceptionWithDeadControlInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestIfExceptionWithDeadControlInputTest),
    pub setup: unsafe fn(
        *mut DeadCodeEliminationTestIfExceptionWithDeadControlInputTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_IF_EXCEPTION_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestIfExceptionWithDeadControlInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestIfExceptionWithDeadControlInputTestVtable {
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
// End

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestEndWithDeadAndStartTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestEndWithDeadAndStartTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestEndWithDeadAndStartTest {
    pub unsafe fn test_body(&self) {
        let dead = self.graph().new_node_2(self.common().dead());
        let start = self.graph().start();
        let r = self.reduce(self.graph().new_node_with_2_nodes(self.common().end(2), dead, start));
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            c"r.Changed()",
            144
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(start));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_end(t));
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
                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                    145,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_END_WITH_DEAD_AND_START_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_end_with_dead_and_start_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_END_WITH_DEAD_AND_START_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"EndWithDeadAndStart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 140)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 140), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 140), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestEndWithDeadAndStartTest>(TestFactoryImpl::<DeadCodeEliminationTestEndWithDeadAndStartTest>::new_dead_code_elimination_test_end_with_dead_and_start_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestEndWithDeadAndStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_END_WITH_DEAD_AND_START_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // End
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestEndWithDeadAndStartTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestEndWithDeadAndStartTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestEndWithDeadAndStartTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestEndWithDeadAndStartTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestEndWithDeadAndStartTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestEndWithDeadAndStartTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestEndWithDeadAndStartTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_END_WITH_DEAD_AND_START_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestEndWithDeadAndStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestEndWithDeadAndStartTestVtable {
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
pub struct DeadCodeEliminationTestEndWithOnlyDeadInputsTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestEndWithOnlyDeadInputsTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestEndWithOnlyDeadInputsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(inputs, [Ptr<Node>; MAX_INPUTS as usize]);
        let mut input_count_i: i32 = 1;
        while input_count_i <= MAX_INPUTS - 1 {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                            151,
                            t.shl_i8_array::<12>(Ptr::new(rt::literal(b"input_count\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(input_count),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !input_count_done {
                        {
                            for i in 0..input_count {
                                *inputs.cast::<Ptr<Node>>().offset(i as isize).m() =
                                    self.graph().new_node_2(self.common().dead());
                            }
                            let r = self.reduce(self.graph().new_node_with_input_count(
                                self.common().end(input_count as usize),
                                input_count,
                                inputs.cast(),
                                false,
                            ));
                            assert_true!(
                                r.changed(),
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
                                c"r.Changed()",
                                157
                            );
                            expect_that_4!(
                                Ptr::to(&mut r.replacement()),
                                c"r.replacement()",
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
                                158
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

pub static DEAD_CODE_ELIMINATION_TEST_END_WITH_ONLY_DEAD_INPUTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_end_with_only_dead_inputs_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_END_WITH_ONLY_DEAD_INPUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"EndWithOnlyDeadInputs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 149)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 149), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 149), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestEndWithOnlyDeadInputsTest>(TestFactoryImpl::<DeadCodeEliminationTestEndWithOnlyDeadInputsTest>::new_dead_code_elimination_test_end_with_only_dead_inputs_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestEndWithOnlyDeadInputsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_END_WITH_ONLY_DEAD_INPUTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestEndWithOnlyDeadInputsTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestEndWithOnlyDeadInputsTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestEndWithOnlyDeadInputsTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestEndWithOnlyDeadInputsTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestEndWithOnlyDeadInputsTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestEndWithOnlyDeadInputsTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestEndWithOnlyDeadInputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_END_WITH_ONLY_DEAD_INPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestEndWithOnlyDeadInputsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestEndWithOnlyDeadInputsTestVtable {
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
pub struct DeadCodeEliminationTestMergeWithOnlyDeadInputsTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestMergeWithOnlyDeadInputsTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestMergeWithOnlyDeadInputsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(inputs, [Ptr<Node>; (MAX_INPUTS + 1) as usize]);
        let mut input_count_i: i32 = 1;
        while input_count_i <= MAX_INPUTS - 1 {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                            169,
                            t.shl_i8_array::<12>(Ptr::new(rt::literal(b"input_count\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(input_count),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !input_count_done {
                        {
                            for i in 0..input_count {
                                *inputs.cast::<Ptr<Node>>().offset(i as isize).m() =
                                    self.graph().new_node_2(self.common().dead());
                            }
                            let r = self.reduce(self.graph().new_node_with_input_count(
                                self.common().merge(input_count),
                                input_count,
                                inputs.cast(),
                                false,
                            ));
                            assert_true!(
                                r.changed(),
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
                                c"r.Changed()",
                                175
                            );
                            expect_that_4!(
                                Ptr::to(&mut r.replacement()),
                                c"r.replacement()",
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
                                176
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

pub static DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONLY_DEAD_INPUTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_merge_with_only_dead_inputs_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONLY_DEAD_INPUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeWithOnlyDeadInputs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 167)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 167), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 167), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestMergeWithOnlyDeadInputsTest>(TestFactoryImpl::<DeadCodeEliminationTestMergeWithOnlyDeadInputsTest>::new_dead_code_elimination_test_merge_with_only_dead_inputs_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestMergeWithOnlyDeadInputsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONLY_DEAD_INPUTS_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Merge
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestMergeWithOnlyDeadInputsTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestMergeWithOnlyDeadInputsTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestMergeWithOnlyDeadInputsTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestMergeWithOnlyDeadInputsTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestMergeWithOnlyDeadInputsTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestMergeWithOnlyDeadInputsTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestMergeWithOnlyDeadInputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONLY_DEAD_INPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestMergeWithOnlyDeadInputsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestMergeWithOnlyDeadInputsTestVtable {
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
pub struct DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest {
    pub unsafe fn test_body(&self) {
        let v0 = self.parameter(0);
        let v1 = self.parameter(1);
        let c0 = self.graph().new_node_with_3_nodes(OP0.p(), v0, self.graph().start(), self.graph().start());
        let c1 = self.graph().new_node_2(self.common().dead());
        let e0 = self.graph().new_node_with_3_nodes(OP0.p(), v0, self.graph().start(), c0);
        let e1 = self.graph().new_node_with_3_nodes(OP0.p(), v1, self.graph().start(), c1);
        let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), c0, c1);
        let phi =
            self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), v0, v1, merge);
        let ephi = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), e0, e1, merge);
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(phi);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(v0);
            rt::temp!(t_3, MockSpec_3);
            editor.gmock_replace(t_3.p(), a, t_2.live());
            t_3.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 194, c"editor".p(), c"Replace(phi, v0)".p());
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(ephi);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(e0);
            rt::temp!(t_3, MockSpec_3);
            editor.gmock_replace(t_3.p(), a, t_2.live());
            t_3.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 195, c"editor".p(), c"Replace(ephi, e0)".p());
        }
        let r = self.reduce_advanced_reducer_editor(editor.cast(), merge);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            c"r.Changed()",
            197
        );
        expect_eq_5!(
            c0.p(),
            Ptr::to(&mut r.replacement()),
            c"c0",
            c"r.replacement()",
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            198
        );
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_merge_with_one_live_and_one_dead_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeWithOneLiveAndOneDeadInput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 181)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 181), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 181), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest>(TestFactoryImpl::<DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest>::new_dead_code_elimination_test_merge_with_one_live_and_one_dead_input_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest),
    pub setup: unsafe fn(
        *mut DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestMergeWithOneLiveAndOneDeadInputTestVtable {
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
pub struct DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest {
    pub unsafe fn test_body(&self) {
        let v0 = self.parameter(0);
        let v1 = self.parameter(1);
        let v2 = self.parameter(2);
        let v3 = self.parameter(3);
        let c0 = self.graph().new_node_with_3_nodes(OP0.p(), v0, self.graph().start(), self.graph().start());
        let c1 = self.graph().new_node_2(self.common().dead());
        let c2 = self.graph().new_node_2(self.common().dead());
        let c3 = self.graph().new_node_with_3_nodes(OP0.p(), v3, self.graph().start(), c0);
        let e0 = self.graph().start();
        let e1 = self.graph().new_node_with_3_nodes(OP0.p(), v1, e0, c0);
        let e2 = self.graph().new_node_with_3_nodes(OP0.p(), v2, e1, c0);
        let e3 = self.graph().new_node_with_3_nodes(OP0.p(), v3, self.graph().start(), c3);
        let merge = self.graph().new_node_with_4_nodes(self.common().merge(4), c0, c1, c2, c3);
        let phi = self.graph().new_node_with_5_nodes(
            self.common().phi(MachineRepresentation::Tagged, 4),
            v0,
            v1,
            v2,
            v3,
            merge,
        );
        let ephi = self.graph().new_node_with_5_nodes(self.common().effect_phi(4), e0, e1, e2, e3, merge);
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(phi);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            editor.gmock_revisit(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function<*const __policy_storage, *mut Node>>(
                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                    222,
                    c"editor".p(),
                    c"Revisit(phi)".p(),
                );
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(ephi);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            editor.gmock_revisit(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function<*const __policy_storage, *mut Node>>(
                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                    223,
                    c"editor".p(),
                    c"Revisit(ephi)".p(),
                );
        }
        let r = self.reduce_advanced_reducer_editor(editor.cast(), merge);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            c"r.Changed()",
            225
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(c0));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(c3));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                        226,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    Matcher<MachineRepresentation>,
                    t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Tagged)
                );
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(v0));
                rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(v3));
                rt::object!(Matcher<Ptr<Node>>, t_4 = <Matcher<Ptr<Node>>>::construct_from_value(r.replacement()));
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                        228,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(e0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(e3));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(r.replacement()));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_effect_phi(t, t_2, t_3));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_5 = make_predicate_formatter_from_matcher(t_4)
            );
            t_5.call(gtest_ar.p(), c"ephi".p(), ephi.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                    229,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_merge_with_two_live_and_two_dead_inputs_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeWithTwoLiveAndTwoDeadInputs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 202)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 202), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 202), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest>(TestFactoryImpl::<DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest>::new_dead_code_elimination_test_merge_with_two_live_and_two_dead_inputs_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest),
    pub setup: unsafe fn(
        *mut DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_MERGE_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestMergeWithTwoLiveAndTwoDeadInputsTestVtable {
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
// Loop

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestLoopWithDeadFirstInputTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestLoopWithDeadFirstInputTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestLoopWithDeadFirstInputTest {
    pub unsafe fn test_body(&self) {
        rt::local!(inputs, [Ptr<Node>; (MAX_INPUTS + 1) as usize]);
        let mut input_count_i: i32 = 1;
        while input_count_i <= MAX_INPUTS - 1 {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                            239,
                            t.shl_i8_array::<12>(Ptr::new(rt::literal(b"input_count\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(input_count),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !input_count_done {
                        {
                            inputs.m()[0] = self.graph().new_node_2(self.common().dead());
                            for i in 1..input_count {
                                *inputs.cast::<Ptr<Node>>().offset(i as isize).m() = self.graph().start();
                            }
                            let r = self.reduce(self.graph().new_node_with_input_count(
                                self.common().loop_(input_count, Ptr::to(&mut FeedbackSource::new())),
                                input_count,
                                inputs.cast(),
                                false,
                            ));
                            assert_true!(
                                r.changed(),
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
                                c"r.Changed()",
                                246
                            );
                            expect_that_4!(
                                Ptr::to(&mut r.replacement()),
                                c"r.replacement()",
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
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

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_DEAD_FIRST_INPUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_loop_with_dead_first_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_DEAD_FIRST_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoopWithDeadFirstInput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 237)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 237), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 237), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestLoopWithDeadFirstInputTest>(TestFactoryImpl::<DeadCodeEliminationTestLoopWithDeadFirstInputTest>::new_dead_code_elimination_test_loop_with_dead_first_input_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestLoopWithDeadFirstInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_DEAD_FIRST_INPUT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Loop
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestLoopWithDeadFirstInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestLoopWithDeadFirstInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestLoopWithDeadFirstInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestLoopWithDeadFirstInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestLoopWithDeadFirstInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestLoopWithDeadFirstInputTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestLoopWithDeadFirstInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_DEAD_FIRST_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestLoopWithDeadFirstInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestLoopWithDeadFirstInputTestVtable {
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
pub struct DeadCodeEliminationTestLoopWithOnlyDeadInputsTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestLoopWithOnlyDeadInputsTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestLoopWithOnlyDeadInputsTest {
    pub unsafe fn test_body(&self) {
        rt::local!(inputs, [Ptr<Node>; (MAX_INPUTS + 1) as usize]);
        let mut input_count_i: i32 = 1;
        while input_count_i <= MAX_INPUTS - 1 {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                            254,
                            t.shl_i8_array::<12>(Ptr::new(rt::literal(b"input_count\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(input_count),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !input_count_done {
                        {
                            for i in 0..input_count {
                                *inputs.cast::<Ptr<Node>>().offset(i as isize).m() =
                                    self.graph().new_node_2(self.common().dead());
                            }
                            let r = self.reduce(self.graph().new_node_with_input_count(
                                self.common().loop_(input_count, Ptr::to(&mut FeedbackSource::new())),
                                input_count,
                                inputs.cast(),
                                false,
                            ));
                            assert_true!(
                                r.changed(),
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
                                c"r.Changed()",
                                260
                            );
                            expect_that_4!(
                                Ptr::to(&mut r.replacement()),
                                c"r.replacement()",
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
                                261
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

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONLY_DEAD_INPUTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_loop_with_only_dead_inputs_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONLY_DEAD_INPUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoopWithOnlyDeadInputs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 252)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 252), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 252), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestLoopWithOnlyDeadInputsTest>(TestFactoryImpl::<DeadCodeEliminationTestLoopWithOnlyDeadInputsTest>::new_dead_code_elimination_test_loop_with_only_dead_inputs_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestLoopWithOnlyDeadInputsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONLY_DEAD_INPUTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestLoopWithOnlyDeadInputsTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestLoopWithOnlyDeadInputsTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestLoopWithOnlyDeadInputsTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestLoopWithOnlyDeadInputsTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestLoopWithOnlyDeadInputsTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestLoopWithOnlyDeadInputsTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestLoopWithOnlyDeadInputsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONLY_DEAD_INPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestLoopWithOnlyDeadInputsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestLoopWithOnlyDeadInputsTestVtable {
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
pub struct DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest {
    pub unsafe fn test_body(&self) {
        let v0 = self.parameter(0);
        let v1 = self.parameter(1);
        let c0 = self.graph().new_node_with_3_nodes(OP0.p(), v0, self.graph().start(), self.graph().start());
        let c1 = self.graph().new_node_2(self.common().dead());
        let e0 = self.graph().new_node_with_3_nodes(OP0.p(), v0, self.graph().start(), c0);
        let e1 = self.graph().new_node_with_3_nodes(OP0.p(), v1, self.graph().start(), c1);
        let loop_ =
            self.graph().new_node_with_2_nodes(self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())), c0, c1);
        let phi =
            self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), v0, v1, loop_);
        let ephi = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), e0, e1, loop_);
        let terminate = self.graph().new_node_with_2_nodes(self.common().terminate(), ephi, loop_);
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(phi);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(v0);
            rt::temp!(t_3, MockSpec_3);
            editor.gmock_replace(t_3.p(), a, t_2.live());
            t_3.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 280, c"editor".p(), c"Replace(phi, v0)".p());
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(ephi);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            t_2.p().construct_from_value(e0);
            rt::temp!(t_3, MockSpec_3);
            editor.gmock_replace(t_3.p(), a, t_2.live());
            t_3.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 281, c"editor".p(), c"Replace(ephi, e0)".p());
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(terminate);
            let a = t.live();
            rt::temp!(t_2, Matcher<Ptr<Node>>);
            is_dead(t_2.p());
            rt::temp!(t_3, MockSpec_3);
            editor.gmock_replace(t_3.p(), a, t_2.live());
            t_3.live().call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<tuple_2<Ptr<Node>, Ptr<Node>>, function_5<*const __policy_storage, *mut Node, *mut Node>>(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 282, c"editor".p(), c"Replace(terminate, IsDead())".p());
        }
        let r = self.reduce_advanced_reducer_editor(editor.cast(), loop_);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            c"r.Changed()",
            284
        );
        expect_eq_5!(
            c0.p(),
            Ptr::to(&mut r.replacement()),
            c"c0",
            c"r.replacement()",
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            285
        );
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_loop_with_one_live_and_one_dead_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoopWithOneLiveAndOneDeadInput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 266)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 266), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 266), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest>(TestFactoryImpl::<DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest>::new_dead_code_elimination_test_loop_with_one_live_and_one_dead_input_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest),
    pub setup:
        unsafe fn(*mut DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_ONE_LIVE_AND_ONE_DEAD_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestLoopWithOneLiveAndOneDeadInputTestVtable {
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
pub struct DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest {
    pub unsafe fn test_body(&self) {
        let v0 = self.parameter(0);
        let v1 = self.parameter(1);
        let v2 = self.parameter(2);
        let v3 = self.parameter(3);
        let c0 = self.graph().new_node_with_3_nodes(OP0.p(), v0, self.graph().start(), self.graph().start());
        let c1 = self.graph().new_node_2(self.common().dead());
        let c2 = self.graph().new_node_2(self.common().dead());
        let c3 = self.graph().new_node_with_3_nodes(OP0.p(), v3, self.graph().start(), c0);
        let e0 = self.graph().start();
        let e1 = self.graph().new_node_with_3_nodes(OP0.p(), v1, e0, c0);
        let e2 = self.graph().new_node_with_3_nodes(OP0.p(), v2, e1, c0);
        let e3 = self.graph().new_node_with_3_nodes(OP0.p(), v3, self.graph().start(), c3);
        let loop_ = self.graph().new_node_with_4_nodes(
            self.common().loop_(4, Ptr::to(&mut FeedbackSource::new())),
            c0,
            c1,
            c2,
            c3,
        );
        let phi = self.graph().new_node_with_5_nodes(
            self.common().phi(MachineRepresentation::Tagged, 4),
            v0,
            v1,
            v2,
            v3,
            loop_,
        );
        let ephi = self.graph().new_node_with_5_nodes(self.common().effect_phi(4), e0, e1, e2, e3, loop_);
        rt::object!(editor = StrictMock::<MockAdvancedReducerEditor>::construct());
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(phi);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            editor.gmock_revisit(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function<*const __policy_storage, *mut Node>>(
                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                    309,
                    c"editor".p(),
                    c"Revisit(phi)".p(),
                );
        }
        {
            rt::temp!(t, Matcher<Ptr<Node>>);
            t.p().construct_from_value(ephi);
            rt::temp!(t_2, MockSpec<TupleMatcher<Matcher<Ptr<Node>>>>);
            editor.gmock_revisit(t_2.p(), t.live());
            t_2.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<tuple_1<Ptr<Node>>, function<*const __policy_storage, *mut Node>>(
                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                    310,
                    c"editor".p(),
                    c"Revisit(ephi)".p(),
                );
        }
        let r = self.reduce_advanced_reducer_editor(editor.cast(), loop_);
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            c"r.Changed()",
            312
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(c0));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(c3));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_loop(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"r.replacement()".p(), Ptr::to(&mut r.replacement()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                        313,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    Matcher<MachineRepresentation>,
                    t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Tagged)
                );
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(v0));
                rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(v3));
                rt::object!(Matcher<Ptr<Node>>, t_4 = <Matcher<Ptr<Node>>>::construct_from_value(r.replacement()));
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
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                        315,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(e0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(e3));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(r.replacement()));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_effect_phi(t, t_2, t_3));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_5 = make_predicate_formatter_from_matcher(t_4)
            );
            t_5.call(gtest_ar.p(), c"ephi".p(), ephi.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                    316,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_loop_with_two_live_and_two_dead_inputs_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoopWithTwoLiveAndTwoDeadInputs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 289)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 289), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 289), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest>(TestFactoryImpl::<DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest>::new_dead_code_elimination_test_loop_with_two_live_and_two_dead_inputs_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest),
    pub setup: unsafe fn(
        *mut DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_LOOP_WITH_TWO_LIVE_AND_TWO_DEAD_INPUTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestLoopWithTwoLiveAndTwoDeadInputsTestVtable {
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
pub struct DeadCodeEliminationTestPhiWithDeadControlInputTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestPhiWithDeadControlInputTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestPhiWithDeadControlInputTest {
    pub unsafe fn test_body(&self) {
        rt::local!(inputs, [Ptr<Node>; (MAX_INPUTS + 1) as usize]);
        for rep in rt::values_in(MACHINE_REPRESENTATIONS.p()) {
            let mut rep_done = false;
            while !rep_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                        326,
                        t.shl_i8_array::<4>(Ptr::new(rt::literal(b"rep\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(rep),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !rep_done {
                    let mut input_count_i: i32 = 1;
                    while input_count_i <= MAX_INPUTS {
                        let mut input_count_done = false;
                        while !input_count_done {
                            let input_count = input_count_i;
                            while !input_count_done {
                                rt::local!(gtest_trace_2, ScopedTrace);
                                {
                                    rt::object!(t = Message::construct());
                                    gtest_trace_2.construct_message(
                                        c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                                        327,
                                        t.shl_i8_array::<12>(Ptr::new(rt::literal(b"input_count\0")))
                                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                            .shl(input_count),
                                    );
                                }
                                let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                while !input_count_done {
                                    {
                                        for i in 0..input_count {
                                            *inputs.cast::<Ptr<Node>>().offset(i as isize).m() = self.parameter(i);
                                        }
                                        *inputs.cast::<Ptr<Node>>().offset(input_count as isize).m() =
                                            self.graph().new_node_2(self.common().dead());
                                        let r = self.reduce(self.graph().new_node_with_input_count(
                                            self.common().phi(rep, input_count),
                                            input_count.wrapping_add(1),
                                            inputs.cast(),
                                            false,
                                        ));
                                        assert_true!(
                                            r.changed(),
                                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
                                            c"r.Changed()",
                                            334
                                        );
                                        expect_that_4!(
                                            Ptr::to(&mut r.replacement()),
                                            c"r.replacement()",
                                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
                                            335
                                        );
                                    }
                                    input_count_done = true;
                                }
                            }
                        }
                        input_count_i += 1;
                    }
                    rep_done = true;
                }
            }
        }
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_PHI_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_phi_with_dead_control_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_PHI_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"PhiWithDeadControlInput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 324)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 324), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 324), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestPhiWithDeadControlInputTest>(TestFactoryImpl::<DeadCodeEliminationTestPhiWithDeadControlInputTest>::new_dead_code_elimination_test_phi_with_dead_control_input_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestPhiWithDeadControlInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_PHI_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Phi
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestPhiWithDeadControlInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestPhiWithDeadControlInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestPhiWithDeadControlInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestPhiWithDeadControlInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestPhiWithDeadControlInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestPhiWithDeadControlInputTest),
    pub setup: unsafe fn(*mut DeadCodeEliminationTestPhiWithDeadControlInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_PHI_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestPhiWithDeadControlInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestPhiWithDeadControlInputTestVtable {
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
pub struct DeadCodeEliminationTestEffectPhiWithDeadControlInputTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestEffectPhiWithDeadControlInputTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestEffectPhiWithDeadControlInputTest {
    pub unsafe fn test_body(&self) {
        rt::local!(inputs, [Ptr<Node>; (MAX_INPUTS + 1) as usize]);
        let mut input_count_i: i32 = 1;
        while input_count_i <= MAX_INPUTS {
            let mut input_count_done = false;
            while !input_count_done {
                let input_count = input_count_i;
                while !input_count_done {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::object!(t = Message::construct());
                        gtest_trace.construct_message(
                            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(),
                            347,
                            t.shl_i8_array::<12>(Ptr::new(rt::literal(b"input_count\0")))
                                .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                .shl(input_count),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !input_count_done {
                        {
                            for i in 0..input_count {
                                *inputs.cast::<Ptr<Node>>().offset(i as isize).m() = self.graph().start();
                            }
                            *inputs.cast::<Ptr<Node>>().offset(input_count as isize).m() =
                                self.graph().new_node_2(self.common().dead());
                            let r = self.reduce(self.graph().new_node_with_input_count(
                                self.common().effect_phi(input_count),
                                input_count.wrapping_add(1),
                                inputs.cast(),
                                false,
                            ));
                            assert_true!(
                                r.changed(),
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
                                c"r.Changed()",
                                354
                            );
                            expect_that_4!(
                                Ptr::to(&mut r.replacement()),
                                c"r.replacement()",
                                c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
                                355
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

pub static DEAD_CODE_ELIMINATION_TEST_EFFECT_PHI_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_effect_phi_with_dead_control_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_EFFECT_PHI_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"EffectPhiWithDeadControlInput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 345)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 345), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 345), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestEffectPhiWithDeadControlInputTest>(TestFactoryImpl::<DeadCodeEliminationTestEffectPhiWithDeadControlInputTest>::new_dead_code_elimination_test_effect_phi_with_dead_control_input_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestEffectPhiWithDeadControlInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_EFFECT_PHI_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // effect_phi
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestEffectPhiWithDeadControlInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestEffectPhiWithDeadControlInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestEffectPhiWithDeadControlInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestEffectPhiWithDeadControlInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestEffectPhiWithDeadControlInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestEffectPhiWithDeadControlInputTest),
    pub setup:
        unsafe fn(*mut DeadCodeEliminationTestEffectPhiWithDeadControlInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_EFFECT_PHI_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestEffectPhiWithDeadControlInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestEffectPhiWithDeadControlInputTestVtable {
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
// Terminate

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestTerminateWithDeadControlInputTest {
    pub base: DeadCodeEliminationTest,
}

rt::derives!(DeadCodeEliminationTestTerminateWithDeadControlInputTest, base: DeadCodeEliminationTest);

impl DeadCodeEliminationTestTerminateWithDeadControlInputTest {
    pub unsafe fn test_body(&self) {
        let r = self.reduce(self.graph().new_node_with_2_nodes(
            self.common().terminate(),
            self.graph().start(),
            self.graph().new_node_2(self.common().dead()),
        ));
        assert_true!(
            r.changed(),
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            c"r.Changed()",
            368
        );
        expect_that_4!(
            Ptr::to(&mut r.replacement()),
            c"r.replacement()",
            c"../../test/unittests/compiler/dead-code-elimination-unittest.cc",
            369
        );
    }
}

pub static DEAD_CODE_ELIMINATION_TEST_TERMINATE_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dead_code_elimination_test_terminate_with_dead_control_input_test_test_info() {
    *DEAD_CODE_ELIMINATION_TEST_TERMINATE_WITH_DEAD_CONTROL_INPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeadCodeEliminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateWithDeadControlInput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 364)).0), get_type_id_dead_code_elimination_test(), SuiteApiResolver::<DeadCodeEliminationTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 364), SuiteApiResolver::<DeadCodeEliminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/dead-code-elimination-unittest.cc".p(), 364), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeadCodeEliminationTestTerminateWithDeadControlInputTest>(TestFactoryImpl::<DeadCodeEliminationTestTerminateWithDeadControlInputTest>::new_dead_code_elimination_test_terminate_with_dead_control_input_test())).0).release().cast())
    };
}

impl DeadCodeEliminationTestTerminateWithDeadControlInputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeadCodeEliminationTest::construct(self, 4);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEAD_CODE_ELIMINATION_TEST_TERMINATE_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE));
        // -----------------------------------------------------------------------------
        // Terminate
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeadCodeEliminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationTestTerminateWithDeadControlInputTestVtable {
    pub destroy: unsafe fn(*mut DeadCodeEliminationTestTerminateWithDeadControlInputTest),
    pub delete: unsafe fn(*mut DeadCodeEliminationTestTerminateWithDeadControlInputTest),
    pub set_up: unsafe fn(*mut DeadCodeEliminationTestTerminateWithDeadControlInputTest),
    pub tear_down: unsafe fn(*mut DeadCodeEliminationTestTerminateWithDeadControlInputTest),
    pub test_body: unsafe fn(*mut DeadCodeEliminationTestTerminateWithDeadControlInputTest),
    pub setup:
        unsafe fn(*mut DeadCodeEliminationTestTerminateWithDeadControlInputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEAD_CODE_ELIMINATION_TEST_TERMINATE_WITH_DEAD_CONTROL_INPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DeadCodeEliminationTestTerminateWithDeadControlInputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeadCodeEliminationTestTerminateWithDeadControlInputTestVtable {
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
